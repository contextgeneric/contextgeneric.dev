---
title: '#[cgp_component] — define a component'
description: 'Turn a Rust trait into a CGP component: the names it generates, what the trait may contain, its companion attributes, and the code it expands to.'
sidebar_label: '#[cgp_component]'
sidebar_position: 1
slug: /reference/macros/cgp_component
---

# `#[cgp_component]`

`#[cgp_component]` turns a trait into a [component](./index.md) of [Context-Generic Programming
(CGP)](/docs/), so that it can have several implementations, and each type can choose one.

```rust
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}
```

The trait stays as it is. The macro adds the provider trait `AreaCalculator`, which you implement
with [`#[cgp_impl]`](./cgp_impl.md), and the key `AreaCalculatorComponent`, which you use in
[`delegate_components!`](../wiring/delegate_components.md).

## Forms

The attribute stands on a trait. Its argument names the provider trait.

### Names

By convention, the consumer trait has a verb in its name, as `CanCalculateArea`, and the provider
trait a noun, as `AreaCalculator`. Where no noun fits, use the suffix `Provider`. The long form sets
the other names too:

```rust
#[cgp_component {
    provider: AreaCalculator,
    name: AreaComponent,
    context: Shape,
}]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}
```

| Key | What it names | Default |
| --- | --- | --- |
| `provider` | The provider trait | None, since it is required |
| `name` | The key | The provider trait's name with `Component` behind it |
| `context` | The parameter of the provider trait that stands for the context | `__Context__` |

The key can take parameters of the trait, as `name: AreaComponent<Shape>` on a
`CanCalculateArea<Shape>`. Each one is the bare name of a type or a lifetime of the trait. A
provider has to [name a key](./cgp_impl.md#importing-the-component-key) that differs from the
default.

The macro declares the key beside the trait. A module that re-exports the traits has to re-export
the key with them, as in
`pub use crate::shapes::{AreaCalculator, AreaCalculatorComponent, CanCalculateArea};`.

### Items of the trait

The trait can have any number of methods, associated types, and constants, and a provider implements
them all. An item with a default can be left out in the provider, as in any trait:

```rust
#[cgp_component(RowReader)]
pub trait CanReadRows {
    type Row: Clone;

    const LIMIT: usize = 100;

    fn read_row(&self, index: usize) -> Option<Self::Row>;

    fn limit(&self) -> usize {
        Self::LIMIT
    }
}
```

These features of Rust traits work as well:

- type and lifetime parameters on the trait, with bounds
- supertraits and `where` clauses
- methods without a receiver, and with `self`, `&self`, or `&mut self`
- methods with parameters of their own, with `impl Trait`, and with `async`, for which
  [`#[async_trait]`](./async_trait.md) turns off a lint
- an `unsafe` trait, whose providers need the header `unsafe impl<Context> Doer for Context`

The following forms do not work. The macro refuses some of them with a message, and the others fail
with an error of Rust in the generated code:

| Form | Error | Write instead |
| --- | --- | --- |
| `trait CanFill<const N: usize>` | `const generic parameters are not supported` | A type parameter with an associated constant |
| `trait CanConvert<From: ?Sized, To>` | `E0277` | The `?Sized` parameter last |
| `trait CanConvert<T = u32>` | `defaults for generic parameters are not allowed here` | The parameter without its default |
| `where Self::Size: Clone`, for a type of the trait | `E0275` | `type Size: Clone;` |
| `-> <Self as CanMeasure>::Size` | `E0277` | `-> Self::Size` |
| `fn run(self: Rc<Self>)` | `E0308` | `fn run(this: Rc<Self>)`, called as `<App as CanRun>::run(app)` |
| `fn count(&self, _: u32)`, or a pattern in a default method | `needs a plain name` | A name, such as `_value` |
| `fn find(&self, key: &str) -> &str` | `E0106` | `fn find<'a>(&'a self, key: &str) -> &'a str` |
| `async fn read(&self) -> &Self::Out` | `E0311` | `type Out: 'static;` |
| A default body that calls another method of the trait | `E0599` | [Two components](#errors) |
| `#[deprecated]` or `#[doc(alias = "..")]` on the trait | An error at the attribute | The trait without it |
| `#[cfg(..)]` on a method or a parameter | `E0407` or `E0425` | A component of its own for the method |

A plain Rust trait can have all of these. Six of them are open bugs of the macro: the default for a
parameter, `<Self as CanMeasure>::Size`, the typed receiver, the two borrows, and the attributes on
the trait.

### Companion attributes

These attributes stand below `#[cgp_component]`, in any order:

| Attribute | What it adds |
| --- | --- |
| [`#[use_type(..)]`](../abstract-types/use_type.md) | An abstract type by its bare name, with its trait as a supertrait |
| [`#[extend(..)]`](../dependencies/extend.md) | A supertrait |
| [`#[prefix(..)]`](../namespaces/prefix.md) | A place for the component in a namespace |
| [`#[derive_dyn]`](../runtime-choice/derive_dyn.md) | The choice of a provider while the program runs |
| [`#[derive_dispatch]`](../enum-dispatch/derive_dispatch.md) | Dispatch on the variants of an enum |
| [`#[derive_delegate(..)]`](../wiring/derive_delegate.md) | Dispatch on a parameter in older code, where new code uses `open` |

`#[derive_dyn]` and `#[derive_dispatch]` can stand once. The others can be repeated, and the first
two also take a list. A trait whose methods can fail uses the first one to name the error type of
the context:

```rust
#[cgp_component(Loader)]
#[use_type(HasErrorType.Error)]
pub trait CanLoad {
    fn load(&self, path: &str) -> Result<String, Error>;
}
```

The attributes for a provider's body, such as [`#[uses]`](../dependencies/uses.md) and
[`#[handle_error]`](../error-handling/handle_error.md), belong on the
[provider](./cgp_impl.md#companion-attributes). A component also refuses the form of `#[use_type]`
that sets a type, as `HasScalarType.{Scalar = f64}`, because that choice belongs to a provider.

## Expansion

`CanCalculateArea` from the top of the page expands to the code below. The macro writes the
parameters as `__Context__` and `__Provider__`, which are shortened here:

```rust
// The consumer trait, as written
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

// A context has the consumer trait when it is a provider for itself
impl<Context> CanCalculateArea for Context
where
    Context: AreaCalculator<Context>,
{
    fn area(&self) -> f64 {
        <Context as AreaCalculator<Context>>::area(self)
    }
}

// The provider trait
pub trait AreaCalculator<Context>: IsProviderFor<AreaCalculatorComponent, Context, ()> {
    fn area(context: &Context) -> f64;
}

// A type with an entry for the component passes each call on to the provider in the entry
impl<Provider, Context> AreaCalculator<Context> for Provider
where
    Provider: DelegateComponent<AreaCalculatorComponent>
        + IsProviderFor<AreaCalculatorComponent, Context, ()>,
    Provider::Delegate: AreaCalculator<Context>,
{
    fn area(context: &Context) -> f64 {
        <Provider::Delegate as AreaCalculator<Context>>::area(context)
    }
}

// The key
pub struct AreaCalculatorComponent;
```

A call of `window.area()` takes two steps. The first impl asks for
`Window: AreaCalculator<Window>`. The second one finds the entry in the table of `Window`, which
[`DelegateComponent`](../wiring/delegate_component.md) reads, and calls that provider.
[`IsProviderFor`](../checking/is_provider_for.md) has no part in the call. It lets an error name
what a provider lacks.

### The provider trait

The provider trait has the items of the trait, with the context as its first type parameter. The
other parameters follow, and lifetimes stand in front:

| Trait | Provider trait | Last argument of `IsProviderFor` |
| --- | --- | --- |
| `CanCalculateArea` | `AreaCalculator<Context>` | `()` |
| `CanCalculateArea<Shape>` | `AreaCalculator<Context, Shape>` | `Shape` |
| `CanEncode<Value, Format>` | `Encoder<Context, Value, Format>` | `(Value, Format)` |
| `HasReference<'a, T>` | `ReferenceGetter<'a, Context, T>` | `(Life<'a>, T)`, with [`Life`](../type-level/life.md) |

`self` and `Self` become the context, also in default bodies. `Self::Row` and `Self::LIMIT`, for
items of the trait itself, keep their form and now belong to the provider. So each provider chooses
its own `Row`.

A supertrait becomes a bound on the context. `#[extend(HasName)]` on a `CanGreet` gives this:

```rust
pub trait Greeter<Context>: IsProviderFor<GreeterComponent, Context, ()>
where
    Context: HasName,
{
    fn greet(context: &Context) -> String;
}
```

Rust asks each provider to repeat this bound, even when its body does not need it. Write
[`#[uses(HasName)]`](../dependencies/uses.md), or `#[use_type]` for a trait that brings a type.

### Ready-made providers

The macro also implements the provider trait for these types, which you can name in a table:

| Provider | When | What it calls |
| --- | --- | --- |
| [`UseContext`](../wiring/use_context.md) | Always | The consumer trait of the context |
| [`RedirectLookup`](../namespaces/redirect_lookup.md) | Always | The entry at a path, for `open` and for namespaces |
| [`UseDyn`](../runtime-choice/use_dyn.md) | With `#[derive_dyn]` | The provider in a field |
| [`UseDispatch`](../enum-dispatch/use_dispatch.md) | With `#[derive_dispatch]` | The provider for the current variant |
| [`UseDelegate`](../wiring/use_delegate.md) | With `#[derive_delegate]` | The entry of an inner table |

### Attributes on the trait

Every other attribute on the trait, such as `#[allow(..)]`, is copied to both traits and to their
generated impls. An attribute on a method goes to the method in both traits. For `#[track_caller]`,
this is enough: `Location::caller()` in a provider gives the line that called the consumer trait.
On an `async fn`, the attribute has no effect, and Rust warns about it.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
CgpComponentArgs -> ProviderName
                  | KeyValueArg ( `,` KeyValueArg )* `,`?

ProviderName     -> IDENTIFIER

KeyValueArg      -> `provider` `:` IDENTIFIER
                  | `name` `:` ComponentName
                  | `context` `:` IDENTIFIER

ComponentName    -> IDENTIFIER ( `<` NameParam ( `,` NameParam )* `,`? `>` )?

NameParam        -> LIFETIME_OR_LABEL | IDENTIFIER
```

Each key can appear once, in any order, and `provider` has to be there.

## Errors

**A default body that calls another method of the trait.** In a trait with `one`, the default
`fn two(&self) -> u32 { self.one() * 2 }` fails:

```text
error[E0599]: the method `one` exists for reference `&__Context__`, but its trait bounds were not satisfied
```

`self` is the context in every body, and nothing says yet that the context has `one`. Put `one` into
a component of its own, and make it a supertrait:

```rust
#[cgp_component(OneGetter)]
pub trait CanGetOne {
    fn one(&self) -> u32;
}

#[cgp_component(Doubler)]
#[extend(CanGetOne)]
pub trait CanDouble {
    fn two(&self) -> u32 {
        self.one() * 2
    }
}
```

**A returned borrow beside a second borrowed argument.** This is an open bug. For
`fn find(&self, key: &str) -> &str`, Rust takes the lifetime from `&self`. The provider trait has no
`&self`, so the definition fails with `E0106`, `missing lifetime specifier`. Name the lifetime of
the receiver, here and in each provider:

```rust
#[cgp_component(Finder)]
pub trait CanFind {
    fn find<'a>(&'a self, key: &str) -> &'a str;
}
```

The compiler suggests `key: &'a str` as well. Leave that out, since it asks the caller to keep the
key alive for as long as the result.

Source:
[`cgp_component/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_component)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
