---
title: '#[cgp_impl] — write a provider'
sidebar_label: '#[cgp_impl]'
sidebar_position: 2
slug: /reference/macros/cgp_impl
description: 'Write a CGP provider in ordinary consumer-trait shape, keeping self, Self and the method signatures you already know, instead of the inside-out form.'
---

# `#[cgp_impl]`

Write a provider using consumer-trait syntax, keeping `self`, `Self`, and the method signatures you
already know.

## Overview

In [Context-Generic Programming (CGP)](/docs/), a [provider trait](./cgp_component.md) has a
different shape from the trait it came from. CGP enables pluggable trait implementations in Rust, and
`#[cgp_impl]` is how you write one in the shape you already know. The
original `Self` has moved into an explicit leading type parameter, the implementation targets a small
marker type rather than the type the operation acts on, and the method receiver is a plain parameter.
Written by hand, with `HasDimensions` standing for a trait that supplies `width()` and `height()`, it
looks like this:

```rust
impl<Context> AreaCalculator<Context> for RectangleArea
where
    Context: HasDimensions,
{
    fn area(context: &Context) -> f64 {
        context.width() * context.height()
    }
}
```

Every part of that is correct, and almost every part of it is unfamiliar. The trait carries a
parameter you did not write, `Self` is a type without values, and the block does not mention `self`
anywhere. Written this way, the code does not read as an implementation of `CanCalculateArea`, even
though it is exactly that. The trait needs a `Self` it owns, instead of the type the operation is
really about, so that it can [bypass coherence](/docs/concepts/coherence).

`#[cgp_impl]` gives you back the familiar shape. Write the implementation as though you were
implementing the consumer trait directly, with `self` and `Self` and the signatures from the original
trait, and put the provider's name in the attribute:

```rust
#[cgp_impl(new RectangleArea)]
#[uses(HasDimensions)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.width() * self.height()
    }
}
```

Write providers this way. The macro performs the rewrite for you and produces the form shown earlier,
which you will see in generated code. [`#[uses(HasDimensions)]`](../dependencies/uses.md) states the
dependency the hand-written form put in its `where` clause.

This convenience has one rule you must keep in mind: **inside a `#[cgp_impl]` block, `self` and
`Self` mean the context, not the provider.** The context is the type the method runs on, and
it supplies the values it needs as its own fields. The provider is a type-level name without fields or
values. The program never constructs it, and it holds nothing to read. The macro rewrites `self` to the
context value and `Self` to the context type because the context is the only thing that exists when
the method runs.

## Usage

Apply the attribute to an `impl` block. Its argument names the provider. The argument has the parts
listed below, and only the name is required. This provider reads the context's `width` and `height`
fields through [`#[implicit]`](../fields/implicit.md) arguments, the usual way to read a field:

```rust
#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}
```

| Part | Meaning |
|---|---|
| `new` | Optional. Also emits `pub struct RectangleArea;`, so you need not declare the provider separately. |
| provider name | Required. The type that takes the `Self` position in the generated provider impl. |
| `: ComponentType` | Optional. Overrides which component this provider is registered as implementing. Defaults to the provider trait's path with `Component` appended. |

The default component follows the path you name the trait by. The header `impl AreaCalculator`
registers the provider for `AreaCalculatorComponent`, which must be in scope beside the trait. The
header `impl crate::shapes::AreaCalculator` registers it for
`crate::shapes::AreaCalculatorComponent`, so that module needs no import of the key.
[Importing the component key](#importing-the-component-key) shows what this means for a provider in
another module.

The `for Context` clause is optional. Omitting it, as most examples on this page do, lets the macro
insert a generic context parameter for you: write `impl AreaCalculator`, not
`impl<Context> AreaCalculator for Context`. Name the context explicitly only to bound it in a way the
omitted form cannot express, such as a lifetime or a higher-ranked bound, or to serve one *concrete*
context alone, as in `impl AreaCalculator for Rectangle`. That provider then implements
`AreaCalculator<Rectangle>` and nothing else, and a context still wires it like any other.
[When to use it](#when-to-use-it) says more about choosing between these forms.

Without `new`, the provider struct must already exist. A wiring entry naming a struct nothing
declares is a common and confusing first error.

A provider may be generic. Parameters go in the attribute and in the impl generics together, which is
how a [higher-order provider](/docs/concepts/higher-order-providers) takes an inner provider:

```rust
#[cgp_impl(new ScaledAreaCalculator<InnerCalculator>)]
#[use_provider(InnerCalculator: AreaCalculator)]
impl<InnerCalculator> AreaCalculator {
    fn area(&self, #[implicit] scale_factor: f64) -> f64 {
        let base_area = InnerCalculator::area(self);
        base_area * scale_factor * scale_factor
    }
}
```

### Importing the component key

A provider in a different module from its component needs the component's key as well as its
provider trait. The header names the key without writing it, so
importing the trait alone is not enough. One `use` line brings in both:

```rust
mod providers {
    use cgp::prelude::*;

    use crate::components::{AreaCalculator, AreaCalculatorComponent};

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator {
        fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
            width * height
        }
    }
}
```

You need not remember the key's name. Hover over `AreaCalculator` in the `use` line, and the
trait's documentation ends by naming the component key a provider imports beside it. Or skip the
import and name the trait by its path, as `impl crate::components::AreaCalculator`, which derives
`crate::components::AreaCalculatorComponent` for you. A module that re-exports a provider trait for
other code to implement should re-export the key in the same line,
`pub use crate::components::{AreaCalculator, AreaCalculatorComponent};`, so that both forms work
through it as well. The rule is the same for a component from a library: a provider on CGP's own
[`Computer`](../handlers/components/computer.md) imports `ComputerComponent` beside it from
`cgp::extra::handler`.

Without the key's import, the compiler reports the missing key on the trait's name in the header, as
*cannot find type `AreaCalculatorComponent` in this scope*. For a component in your own crate,
`cargo check` suggests the import, which rust-analyzer offers as a quick fix on the module's first
`use` line. For a component from a library, stable Rust suggests no import.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the import for a component of your crate or of a
library:

```text
error[E0425]: [CGP-E041] the component `AreaCalculatorComponent` is not in scope
  --> src/main.rs:16:10
   |
16 |     impl AreaCalculator {
   |          ^^^^^^^^^^^^^^
   |
help: import the component
   |
11 +     use crate::components::AreaCalculatorComponent;
   |
```

The fix is a suggestion that an editor running `cargo cgp check` offers on the trait's name, as
[Editor integration](/docs/tooling/cargo-cgp/editor-integration#importing-a-component-key)
describes. `cargo cgp check` leads with the root cause for the classes it recognizes.

A key the header cannot derive goes in the `: ComponentType` part, and that key must be in scope
too. That covers a trait imported under another name, as in
`use crate::components::AreaCalculator as Area;`, and a component whose `name:` renames its key or
gives it parameters, as [`#[cgp_component]`](./cgp_component.md#where-the-component-key-lives)
shows. `cargo cgp check` reports those headers as
[`[CGP-E070]`](/docs/tooling/cargo-cgp/error-codes#cgp-e070) and offers to write the part for you, importing
the key when the module lacks it.

### Declaring the provider struct separately

`new` is convenient for a provider used once. But you usually declare the struct yourself when it
implements several provider traits, or when it needs a shape `new` cannot express.

**A provider often implements more than one component.** Each provider trait still needs its own
`#[cgp_impl]` block, but only one of those blocks should declare the struct. Write `new` on exactly
one of them and omit it from the rest:

```rust
#[cgp_impl(new RectangleGeometry)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[cgp_impl(RectangleGeometry)]
impl PerimeterCalculator {
    fn perimeter(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        2.0 * (width + height)
    }
}
```

The first block's `new` declares `pub struct RectangleGeometry;`. The second block names the same
struct without `new` and adds a second impl to it. Writing `new` on more than one block for the same
struct is a duplicate-definition error.

Declaring the struct explicitly is an equally valid style for this same case: write
`pub struct RectangleGeometry;` once, above both blocks, and omit `new` from all of them rather than
from just the second. Either style works. Declaring the struct explicitly reads more consistently once
there are more than two or three blocks, because a reader does not have to find the one block carrying
`new` to know where the struct comes from. Neither style requires
[`#[cgp_provider]`](./cgp_provider.md): the struct is only declared once and reused, and the body of
every block still reads as an ordinary trait impl.

**A struct whose shape `new` cannot express must be declared explicitly, because `new`'s own grammar is
narrow.** `#[cgp_impl(new ...)]` desugars to
[`#[cgp_new_provider]`](./cgp_provider.md#the-struct-cgp_new_provider-declares), and that macro can
only emit two shapes. A plain provider name becomes a unit struct without fields, and a generic
provider becomes a tuple struct with one public
[`PhantomData`](https://doc.rust-lang.org/std/marker/struct.PhantomData.html) field wrapping all of its
generic parameters together, always `pub` and never with a default. You must write by hand anything
the struct needs outside those shapes.

The case you see most often is a default on a [higher-order provider](/docs/reference/glossary#higher-order-provider)'s inner parameter, so an
application can omit the inner provider and fall back to
[`UseContext`](../wiring/use_context.md), which routes back through the context's own
implementation of the component. If `ScaledAreaCalculator` from [Usage](#usage) should default this
way, `new` cannot express it, and you must declare the struct by hand instead:

```rust
pub struct ScaledAreaCalculator<InnerCalculator = UseContext>(PhantomData<InnerCalculator>);
```

Every `#[cgp_impl(ScaledAreaCalculator<InnerCalculator>)]` block implementing a component for it then
looks exactly like the block shown in [Usage](#usage), minus `new`. The same reasoning covers any other
shape `new` cannot express: an extra derive, a visibility narrower than `pub`, or fields beyond that
one blanket `PhantomData`. Declare the struct with whatever shape it needs, and keep every implementing
block written with `#[cgp_impl(ProviderName)]`.

### Companion attributes

The macro processes several attributes on a `#[cgp_impl]` block before the rewrite happens. Together
they let an idiomatic provider state what it needs.

- [`#[implicit]`](../fields/implicit.md) on a parameter removes it from the signature and fills it
  from a same-named field on the context.
- [`#[uses(...)]`](../dependencies/uses.md) adds the traits the provider depends on, reading like
  a `use` statement instead of a hand-written `where Self: Trait` clause.
- [`#[use_type(Trait.Type)]`](../abstract-types/use_type.md) imports an [abstract type](/docs/reference/glossary#abstract-type) and rewrites its
  occurrences to fully qualified form.
- [`#[use_provider(...)]`](../dependencies/use_provider.md) completes an inner provider's bound in a
  [higher-order provider](/docs/reference/glossary#higher-order-provider).
- [`#[default_impl(...)]`](../namespaces/default_impl.md) registers the provider as a namespace's
  per-type default, emitting a delegation impl alongside it, for use with
  [`cgp_namespace!`](../namespaces/cgp_namespace.md).

Each attribute may be repeated. `#[uses]` and `#[use_type]` also take a comma-separated list inside
one attribute, which is the form to prefer: `#[uses(HasName, CanRaiseError<String>)]` reads as one
dependency list. `#[use_provider]` and `#[default_impl]` take one entry per attribute.
`#[use_provider]`'s own argument ends in a bound list joined by `+`, so a comma after it fails to
parse with *expected `+`*, and `#[default_impl]` reads a single `Key in Namespace` spec. Write one
attribute per inner provider and one per registration.

`#[cgp_impl]` does not read `#[extend]`, `#[extend_where]`, or
[`#[impl_generics]`](../dependencies/impl_generics.md), although you may see them on other CGP macros.
Each of them acts on a *generated trait definition*, which a provider impl does not have, so they
belong to [`#[cgp_fn]`](../functions/cgp_fn.md) and, for `#[extend]`, to
[`#[cgp_component]`](./cgp_component.md). Writing one here leaves a name nothing resolves; see
[Common mistakes](#common-mistakes). A bound the implementation needs goes in `#[uses]`, or in the
block's own `where` clause, which passes through untouched.

### Implementing the consumer trait directly

Naming `Self` as the provider bypasses the rewrite entirely and emits the block unchanged as an
ordinary consumer-trait impl on a concrete type. This form requires the `for Context` clause. The
macro rejects an omitted clause with an `Expected context type to be specified` error, because it then
lacks a context to find. The form is useful when you want a hand-written impl while still applying the
companion attributes, which the macro processes before it looks at the provider, so `#[implicit]`,
`#[uses]`, `#[use_type]`, and `#[use_provider]` all work here. Because the macro does not generate a
provider struct here, `new` and the component override do nothing; see
[Common mistakes](#common-mistakes) for what happens if you write them anyway.

```rust
#[cgp_impl(Self)]
#[use_provider(RectangleArea: AreaCalculator)]
impl CanCalculateArea for Rectangle {
    fn area(&self) -> f64 {
        RectangleArea::area(self)
    }
}
```

A direct impl competes with the consumer blanket impl that
[`#[cgp_component]`](./cgp_component.md#under-the-hood) generates, so the same type must not also
wire the component in `delegate_components!`. Doing both makes the two impls overlap, and the
compiler rejects them with `E0119`, *conflicting implementations of trait `CanCalculateArea`*.

## Examples

The most idiomatic form of a provider reads almost like a plain function. Given the `AreaCalculator`
component:

```rust
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}
```

The macro removes the two `#[implicit]` parameters from the signature and replaces them with reads of
the `width` and `height` fields, so the provider requires a context that has them. The `new` keyword
defines `RectangleArea`. A concrete type then wires the component, checks the wiring, and calls
through it:

```rust
#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}

check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}

fn print_area(rect: &Rectangle) {
    println!("area = {}", rect.area());
}
```

`Rectangle` is a [value context](/docs/reference/glossary#value-context) here: the wired type is the
shape whose area is computed. A provider is written the same way for an
[environmental context](/docs/reference/glossary#environmental-context), a type such as `App` that
stands for one application.

## When to use it

**Write providers with `#[cgp_impl]`.** It is the recommended form for every provider, and the cases
that call for something else are narrower than they look.

Prefer the unqualified header from [Usage](#usage), `impl AreaCalculator` without `for Context`, and
let the macro insert the context parameter. This keeps a provider reading like an ordinary trait impl.
Name the context explicitly only when the short form cannot express a bound, such as a lifetime or a
higher-ranked bound. State a trait the context must implement with `#[uses]`, not with a
`where Self: Trait` clause.

Naming a *concrete* type as that context, as in `impl AreaCalculator for Rectangle`, is a different
choice. Keep it distinct from the
[`#[cgp_impl(Self)]` form](#implementing-the-consumer-trait-directly), which looks similar but does
something else. The concrete-context form still produces a named provider that a context wires like
any other. The `Self` form does not produce a provider at all.

Use something else in these cases:

- **The trait has only one implementation.** [`#[cgp_fn]`](../functions/cgp_fn.md) builds it from a plain
  function without a component, a provider, or wiring, which is the bottom tier of
  [Modularity Hierarchy](/docs/concepts/modularity-hierarchy).
- **You want to implement the consumer trait directly on one concrete type.** Use the
  [`#[cgp_impl(Self)]` form](#implementing-the-consumer-trait-directly), which keeps the companion
  attributes while emitting an ordinary impl. Switch to a named provider once a second type wants the
  same implementation.

Needing to [declare the provider struct separately](#declaring-the-provider-struct-separately) is not
by itself a reason to drop to [`#[cgp_provider]`](./cgp_provider.md). Use the raw form only when
you need the provider-trait shape itself: a bound the short form cannot express, or a rare construct
`#[cgp_impl]`'s rewrite does not support, whether from a limitation or a bug.

## Under the hood

`#[cgp_impl]` desugars to [`#[cgp_provider]`](./cgp_provider.md). It moves the context type to the
leading position of the provider trait, swaps the provider name into the `Self` position, and rewrites
every `self`/`Self`. From this input, with the context named explicitly for clarity:

```rust
#[cgp_impl(new ValueToString)]
impl<Context> FooProvider for Context {
    fn foo(&self, value: u32) -> String {
        value.to_string()
    }
}
```

Because the attribute includes `new`, the macro also produces the provider struct alongside the
provider impl and its `IsProviderFor` impl:

```rust
impl<Context> FooProvider<Context> for ValueToString {
    fn foo(__context__: &Context, value: u32) -> String {
        value.to_string()
    }
}

impl<Context> IsProviderFor<FooProviderComponent, Context, ()> for ValueToString {}

pub struct ValueToString;
```

A few things changed. The trait gained `Context` as its leading argument. The `Self` type became the
provider. `&self` became the explicit parameter `__context__: &Context`. The macro rewrites every
`self` in a body to that identifier, and every `Self` to the context type.

The receiver identifier is the context type's name in snake case, wrapped in double underscores
unless it already starts with an underscore. Both `Context` and the default `__Context__` become
`__context__`, and a concrete context gets its own name, so `for Rectangle` gives `__rectangle__`. A
context that is not a single identifier, such as `App<'a>`, falls back to `__context__`.

When you omit `for Context`, the only difference is that the inserted parameter is `__Context__`. The
`RectangleArea` provider from the [Overview](#overview) expands to:

```rust
impl<__Context__> AreaCalculator<__Context__> for RectangleArea
where
    __Context__: HasDimensions,
{
    fn area(__context__: &__Context__) -> f64 {
        __context__.width() * __context__.height()
    }
}

impl<__Context__> IsProviderFor<AreaCalculatorComponent, __Context__, ()> for RectangleArea
where
    __Context__: HasDimensions,
{}

pub struct RectangleArea;
```

The companion attributes run first. `#[uses(HasDimensions)]` became the `__Context__: HasDimensions`
bound above. An [`#[implicit]`](../fields/implicit.md) argument becomes a `HasField` bound on the
context and a `get_field` read at the top of the body, cloned when the argument is owned. So the
[Examples](#examples) provider expands, with `Symbol!` standing for the type-level field names, to:

```rust
impl<__Context__> AreaCalculator<__Context__> for RectangleArea
where
    __Context__: HasField<Symbol!("width"), Value = f64>
        + HasField<Symbol!("height"), Value = f64>,
{
    fn area(__context__: &__Context__) -> f64 {
        let width: f64 = __context__.get_field(PhantomData::<Symbol!("width")>).clone();
        let height: f64 = __context__.get_field(PhantomData::<Symbol!("height")>).clone();
        width * height
    }
}
```

The generated `IsProviderFor` impl copies the provider impl's signature, drops the body, and keeps the
`where` clause, capturing the provider's dependencies for error reporting. Its arguments are the
component name, the context, and a tuple of any remaining provider-trait parameters,
so a provider for `ComputerRef<Context, Code, Input>` gets
`IsProviderFor<ComputerRefComponent, Context, (Code, Input)>`.

**An associated type or const the block declares is the provider's own.** The macro leaves
`Self::Output` alone in a provider that supplies `type Output`, because it gathers the block's own
associated-item names first and skips any `Self::` path starting with one. In the emitted impl, `Self` is
the provider struct, which is the type that declares `Output`, so the path still resolves. A
`Self::LIMIT` naming a const the block declares reads that const through its qualified provider path,
even when a [`#[uses]`](../dependencies/uses.md) trait declares a const of the same name, and
`<Self as HasLimit>::LIMIT` reads the context's. The macro still rewrites every other `Self` in the block,
including one naming an [abstract type](/docs/reference/glossary#abstract-type) the *context* supplies.

**The rewrite is scoped to the block's own method bodies.** An item nested *inside* a body, such as a
local `struct` with its own impl, a helper `fn`, or an inline `trait`, introduces a fresh `self`/`Self`
that belongs to that item, exactly as in ordinary Rust, and the macro leaves it alone. The macro
rewrites closures, which capture the enclosing `self`, like any other expression.

## Formal grammar

The attribute argument names the provider, optionally preceded by `new` and followed by a
component-type override, in the Rust Reference's
[notation](https://doc.rust-lang.org/reference/notation.html):

```ebnf
CgpImplArgs   -> `new`? ProviderType ( `:` ComponentType )?

ProviderType  -> Type
ComponentType -> Type
```

`ProviderType` is the type taking the `Self` position of the generated impl: a plain provider name, a
generic provider such as `ScaledAreaCalculator<InnerCalculator>`, or the literal `Self` for the
passthrough form. `ComponentType` overrides the component in the generated `IsProviderFor` impl,
defaulting to the provider trait's path with `Component` appended to its last segment. Both are Rust
`Type` productions.

## Common mistakes

**One nesting case escapes the scoping rule.** An item written inside a `macro!( … )` invocation has
its `self`/`Self` rewritten too, because a token-level rewrite cannot see the scope the macro will
eventually create. A `self::` *module* path inside a macro invocation is safe: the trailing `::`
distinguishes the two meanings of `self`, and only the value form is rewritten.

**The compiler, not the macro, reports a misplaced companion attribute.** The macro re-attaches an
attribute it does not recognize to the generated provider impl rather than dropping it, so
`#[allow(...)]` and similar attributes carry over unaffected. A stray `#[extend(HasName)]` therefore
produces a *cannot find attribute `extend` in this scope* error on the attribute's own line, and it
does not mention `#[cgp_impl]`.

**The macro does not check a `: ComponentType` override against the trait.** A component that
does not belong to the provider trait registers the provider under the wrong key, and the provider
trait's own `IsProviderFor` supertrait, which names the real component, rejects the generated impl:

```text
error[E0277]: the trait bound `Wrong: IsProviderFor<AreaCalculatorComponent, __Context__>` is not satisfied
```

Leave the override out unless the component's marker departs from the `{Trait}Component`
convention.

**A `#[default_impl]` registration works only when the header omits `for Context`.** The
registration copies the impl's generic parameters as written, before the macro inserts the context.
On the explicit `impl<Context> ShowImpl<String> for Context` form, the copied `Context` appears
nowhere in the registration, and the compiler rejects it:

```text
error[E0207]: the type parameter `Context` is not constrained by the impl trait, self type, or predicates
```

Write the header as `impl ShowImpl<String>` instead.

**The `Self` form accepts `new` and a component override, then ignores both.** Writing
`#[cgp_impl(new Self)]` or `#[cgp_impl(Self: SomeComponent)]` parses and compiles, but has exactly the
same effect as a plain `#[cgp_impl(Self)]`. The macro does not declare a struct, and it never consults
the component override, because this form builds neither a provider nor an `IsProviderFor` impl for
either one to apply to. Leave both out. A [`#[default_impl]`](../namespaces/default_impl.md) on this
form is not ignored: the macro still emits its registration, with `type Delegate = Self`, which inside
that impl names the key rather than a provider. Leave it out too.

## Related constructs

- [`#[cgp_component]`](./cgp_component.md) — defines the component this implements.
- [`#[cgp_provider]` and `#[cgp_new_provider]`](./cgp_provider.md) — the lower-level forms `#[cgp_impl]`
  desugars to, the latter equivalent to `#[cgp_impl(new ...)]`.
- [`#[cgp_fn]`](../functions/cgp_fn.md) — the lighter alternative when one implementation is enough.
- [`delegate_components!`](../wiring/delegate_components.md) — wires the provider onto a type.
- [`check_components!`](../checking/check_components.md) — verifies the wiring resolves.
- [`#[implicit]`](../fields/implicit.md), [`#[uses]`](../dependencies/uses.md),
  [`#[use_type]`](../abstract-types/use_type.md), [`#[use_provider]`](../dependencies/use_provider.md),
  [`#[default_impl]`](../namespaces/default_impl.md) — the companion attributes.

The ideas behind it:

- [Consumer and provider traits](/docs/concepts/consumer-and-provider-traits) — the provider-trait
  shape this macro hides.
- [Impl-side dependencies](/docs/concepts/impl-side-dependencies) — what the block's `where` clause
  is really doing.

To see it taught as a sequence of small steps rather than as a reference, the
[Static Dispatch tutorial](/docs/tutorials/area-calculation/static-dispatch) builds `#[cgp_component]`
and `#[cgp_impl]` up from the same coherence failure that
[Bypassing coherence](/docs/concepts/coherence) explains from the other side.

## Source

- Entry point: [`cgp_impl.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-lib/src/cgp_impl.rs)
- Implementation: [`types/cgp_impl/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_impl/)
- The `self`/`Self` rewrite: [`visitors/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/visitors/)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
