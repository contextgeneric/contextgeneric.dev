---
title: '#[cgp_impl] — write a provider'
description: 'Write a provider for a CGP component like an ordinary trait impl: the header, the component key, what self means, the attributes, and the expansion.'
sidebar_label: '#[cgp_impl]'
sidebar_position: 2
slug: /reference/macros/cgp_impl
---

# `#[cgp_impl]`

`#[cgp_impl]` writes a [provider](./index.md), which is one implementation of a component in
[Context-Generic Programming (CGP)](/docs/). The block looks like an ordinary impl, and has the
method signatures of the trait that callers use.

```rust
#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}
```

`RectangleArea` is the name of the provider. It implements the component that
`#[cgp_component(AreaCalculator)]` [defines](./cgp_component.md), for every type with the fields
`width` and `height`. Such a type names it in
[`delegate_components!`](../wiring/delegate_components.md).

## Forms

The attribute names the provider, and the header names the provider trait.

### The provider

With `new`, the macro declares the struct `RectangleArea`. Leave `new` out when the struct exists
already. This is so for a provider that implements a second component, where a second `new` fails
with `E0428`.

A provider can have parameters, which stand in the attribute and on the impl. This one wraps another
provider:

```rust
#[cgp_impl(new ScaledArea<Inner>)]
#[use_provider(Inner: AreaCalculator)]
impl<Inner> AreaCalculator {
    fn area(&self, #[implicit] scale: f64) -> f64 {
        Inner::area(self) * scale * scale
    }
}
```

The parameters behind `new` are bare names of types and lifetimes. Declare the struct yourself when
you need more, such as a default, a const parameter, an unsized parameter, a derive, or a private
struct. The impl then has no `new`:

```rust
use core::marker::PhantomData;

use cgp::core::component::UseContext;

pub struct ScaledArea<Inner = UseContext>(pub PhantomData<Inner>);

#[cgp_impl(ScaledArea<Inner>)]
#[use_provider(Inner: AreaCalculator)]
impl<Inner> AreaCalculator {
    fn area(&self, #[implicit] scale: f64) -> f64 {
        Inner::area(self) * scale * scale
    }
}
```

The struct that `new` declares is `pub`. An associated type of its provider therefore cannot be a
private type (`E0446`).

### The header

| Header | The provider serves |
| --- | --- |
| `impl AreaCalculator` | Every type that satisfies the bounds; the usual form |
| `impl<Context> AreaCalculator for Context` | The same, with a name for the type |
| `impl AreaCalculator for Window` | `Window` alone, which still has to name the provider in its table |
| `impl<T> AreaCalculator for Vec<T>` | Each `Vec<T>` |

The short form takes every bound, in `#[uses]` or in a `where` clause on `Self`, such as
`where for<'a> &'a Self: IntoIterator`. An `unsafe` trait is the one case that needs the form with a
name, as in `unsafe impl<Context> Doer for Context`.

The parameters of the trait follow its name, as in `impl AreaCalculator<Circle>` for a
`CanCalculateArea<Shape>`.

### Importing the component key {#importing-the-component-key}

The header also stands for the [key](/docs/reference/glossary#component-marker) of the component.
The macro adds `Component` to the name in the header, and expects `AreaCalculatorComponent` to be in
scope. In another module than the component, import both:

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

You can also write the path in the header, as `impl crate::components::AreaCalculator`, and import
neither. The same rule holds for the components of a library. A provider for CGP's
[`Computer`](../handlers/components/computer.md) imports `ComputerComponent` beside it. The
documentation of each provider trait names its key, and your editor shows it when you hover over the
trait.

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names a missing import, and [your
editor](/docs/tooling/cargo-cgp/editor-integration) can add it:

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

Some keys have another name, because the component [sets it](./cgp_component.md#names) or because
you import the trait under an alias. Put such a key behind the provider:

```rust
#[cgp_impl(new UnitArea: AreaComponent)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        1.0
    }
}
```

### Companion attributes

These attributes stand below `#[cgp_impl]`, in any order:

| Attribute | What it does |
| --- | --- |
| [`#[implicit]`](../fields/implicit.md), on an argument | Reads the argument from a field of the context |
| [`#[uses(..)]`](../dependencies/uses.md) | Asks for a trait that the body calls on `self` |
| [`#[use_type(..)]`](../abstract-types/use_type.md) | Brings in an abstract type under a short name |
| [`#[use_provider(..)]`](../dependencies/use_provider.md) | Asks for a provider trait of an inner provider |
| [`#[handle_error]`](../error-handling/handle_error.md) | Brings in the error type, and short calls to raise errors |
| [`#[handle_log]`](../logging/handle_log.md) | Brings in the macros such as `log_info!` |
| [`#[default_impl(..)]`](../namespaces/default_impl.md) | Registers the provider in a namespace; needs a header without `for Context` |

`#[handle_error]` and `#[handle_log]` can stand once. The others can be repeated, and `#[uses]`,
`#[use_type]`, and `#[use_provider]` take a list. Any other attribute, such as `#[allow(..)]` or a
doc comment, goes to the generated impl. `#[extend]` changes the definition of a trait, so it
belongs on the component and not here.

### Implementing the consumer trait

With `Self` in place of a provider, the block is an impl of the consumer trait for one type. You can
then use the companion attributes, which a plain `impl` does not take:

```rust
#[cgp_impl(Self)]
impl CanCalculateArea for Window {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}
```

The header needs the `for`. `Window` must not have an entry for the component too, because the entry
would be a second impl of the trait (`E0119`).

## `self` and `Self`

In the block, both words mean the [context](/docs/reference/glossary#context), which is the type
that the method is called on. Only the types and constants that the block itself defines belong to
the provider:

| You write | It means |
| --- | --- |
| `self`, `self.method()` | The value of the context, and its method |
| `Self`, `Self::new()`, `Self::Error` | The type of the context, its function, and its type |
| `Self::Output`, for a type that the block defines | The provider's own type |
| `Self::LIMIT`, for a constant that the block defines | The provider's own constant |
| `<Self as HasLimit>::LIMIT` | The constant of the context |
| `<CountInPairs as Counter<Self>>::one(self)` | The method of the provider `CountInPairs` |

This holds in closures and in the arguments of a macro too. An item inside a method, such as a local
`impl`, has its own `self` and `Self`, as always in Rust. Write such an item outside the arguments
of a macro, because `#[cgp_impl]` cannot recognize it there.

## Expansion

The macro makes the context the first parameter of the provider trait, and puts the provider in the
place of `Self`:

```rust
#[cgp_impl(new RectangleArea)]
#[uses(HasDimensions)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.width() * self.height()
    }
}
```

`HasDimensions` is a trait with the methods `width` and `height`. The block becomes:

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

- **The name of the context** is `__Context__`, or the one in the header. The argument of the method
  is always `__context__`.
- **The second impl** has the same bounds and no body. Through
  [`IsProviderFor`](../checking/is_provider_for.md), the compiler can name the bound that a context
  does not satisfy.
- **An `#[implicit]` argument** becomes a bound and a read at the start of the body, as [its
  page](../fields/implicit.md) shows.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
CgpImplArgs   -> `new`? ProviderType ( `:` ComponentType )?

ProviderType  -> Type
ComponentType -> Type
```

## Errors

**A call of the provider's own method.** In a provider with the methods `one` and `two`,
`self.one()` asks the context for `one`. The call fails with `E0599`, and `cargo cgp check` reports
it as a missing dependency:

```text
error[E0599]: [CGP-E030] the trait `CanCount` is used but not declared as a dependency
```

Do not declare it. With `#[uses(CanCount)]`, the provider would need the trait that it provides, and
no context could use it. Name the provider instead:

```rust
#[cgp_impl(new CountInPairs)]
impl Counter {
    fn one(&self) -> u32 {
        1
    }

    fn two(&self) -> u32 {
        <CountInPairs as Counter<Self>>::one(self) * 2
    }
}
```

**`self` in a format string.** `format!("{self}")` fails with `E0424`, which says that the method
has no `self` parameter. The macro does not look into strings. Write `format!("{}", self)`.

**A struct that `new` cannot declare.** `#[cgp_impl(new Fill<N>)]` on an `impl<const N: usize>`
fails with `E0747`, and an unsized parameter with `E0277`. This is an open bug. Declare the struct
yourself.

Source:
[`cgp_impl/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_impl)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
