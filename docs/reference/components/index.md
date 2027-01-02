---
title: 'Components and their providers'
description: 'Write several implementations of one Rust trait, and let each type choose its own: #[cgp_component], #[cgp_impl], and when a plain trait is enough.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Components and providers

A component is a trait that can have several implementations, of which each type chooses one. The
constructs on this page define components in [Context-Generic Programming (CGP)](/docs/), and write
their implementations, which are called [providers](/docs/reference/glossary#provider).

## Example

`#[cgp_component]` turns the trait `CanCalculateArea` into a component. Two providers implement it,
one for everything with a width and a height, and one for everything with a radius:

```rust
use std::f64::consts::PI;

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

#[cgp_impl(new CircleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] radius: f64) -> f64 {
        PI * radius * radius
    }
}
```

Each [`#[implicit]`](../fields/implicit.md) argument is read from a field of the same name. A type
then names the provider that it uses:

```rust
#[derive(HasField)]
pub struct Window {
    pub width: f64,
    pub height: f64,
}

#[derive(HasField)]
pub struct Plate {
    pub radius: f64,
}

delegate_components! {
    Window {
        AreaCalculatorComponent: RectangleArea,
    }
}

delegate_components! {
    Plate {
        AreaCalculatorComponent: CircleArea,
    }
}
```

`window.area()` and `plate.area()` are now ordinary method calls. A third struct with a width and a
height can name `RectangleArea` too, and does not repeat the calculation.

In plain Rust, you would write one blanket impl for every type with a width and a height, and one
for every type with a radius. Rust rejects the second one, because a type could match both.
[Bypassing coherence](/docs/concepts/coherence) explains this rule, and how CGP stays within it.

## Two traits and a key

`#[cgp_component(AreaCalculator)]` keeps the trait that you wrote, and generates two more items:

| Name | What it is | Who names it |
| --- | --- | --- |
| `CanCalculateArea` | The [consumer trait](/docs/reference/glossary#consumer-trait), as you wrote it | Code that calls `area` |
| `AreaCalculator` | The [provider trait](/docs/reference/glossary#provider-trait), with the same method | The providers |
| `AreaCalculatorComponent` | The [key](/docs/reference/glossary#component-marker) of the component | The tables in `delegate_components!` |

For `plate.area()`, the compiler looks up the key in the table of `Plate`, finds `CircleArea`, and
calls its `area`. It does all of this while it compiles the program, so the call is as direct as one
to a method of `Plate`. [Consumer and provider
traits](/docs/concepts/consumer-and-provider-traits) goes through these steps, and the [Static
Dispatch tutorial](/docs/tutorials/area-calculation/static-dispatch) builds such a program.

## What `self` means in a provider

`CircleArea` is a struct without data, and the program never creates a value of it. The `self` in
its `area` is the `Plate` that the method was called on. This type is called the
[context](/docs/reference/glossary#context), and `Self` names it in the same way. So a provider can
call the other methods of the context on `self`, once it has asked for them with
[`#[uses]`](../dependencies/uses.md).

`#[cgp_impl]` makes this possible. In the code that it generates, the context is a parameter of the
provider trait, and `Self` is the provider, as in `impl<Context> AreaCalculator<Context> for
CircleArea`. You see that form in expansions and in some errors.

## When to use it

Write a component when a trait needs several implementations, and the type that uses the trait
should choose between them. A simpler form is enough in other cases:

| You need | Write |
| --- | --- |
| One implementation, for every type that has what it needs | A function with [`#[cgp_fn]`](../functions/cgp_fn.md) |
| An implementation for each type, which no other type shares | An ordinary trait and its impls |
| Several implementations, each used by several types | A component, and a provider for each |
| The choice in a configuration file | A component with [`#[derive_dyn]`](../runtime-choice/index.md) |

You can move from one form to the next later, and the calls stay as they are. A component also
accepts an ordinary `impl CanCalculateArea for Square`, for a type that needs no provider. For a
fixed set of variants that one place handles, an `enum` and a `match` are clearer.

### What to put in one component

A component can have any number of methods, associated types, and constants. A table names one
provider for all of them, so ask whether a single choice should decide them together. A method and
the type that it returns belong together. So do a `load` and a `save` for the same kind of storage.

Methods that answer different questions are better apart. A trait `Shape` with `area`, `describe`,
and `rotate` has these effects:

- **Needs:** each provider has to satisfy the needs of all three methods, and each type that only
  calls `area` has to supply them.
- **Wrappers:** a [provider that wraps another](/docs/concepts/higher-order-providers) has to pass
  on the methods that it does not change. If such a method has a default body, the compiler does not
  ask for it. A wrapper that leaves it out then runs the default, and skips the inner provider.
- **Attributes:** `#[derive_dyn]` and [`#[derive_dispatch]`](../enum-dispatch/derive_dispatch.md)
  refuse the whole trait when one method does not fit them.

### What the trait acts on

`CanCalculateArea` acts on the type that has the method. That type gets one provider for the whole
program, which suits a type that stands for your application, such as `App`. When two applications
should treat the same type differently, make that type a parameter, as in `CanCalculateArea<Shape>`,
and let each application choose. Decide this before the trait has callers, since a new parameter
changes all of them. [Modularity Hierarchy](/docs/concepts/modularity-hierarchy) compares the two.

## Rules for the group

- **Imports:** all constructs of the group are in the prelude.
- **Import the key beside the provider trait.** A provider in another module than its component
  needs both, as in `use crate::shapes::{AreaCalculator, AreaCalculatorComponent};`. The page of
  [`#[cgp_impl]`](./cgp_impl.md#importing-the-component-key) has the details.
- **Check each table.** An entry alone does not show that the type has what the provider needs.
  [`check_components!`](../checking/check_components.md) does:

  ```rust
  check_components! {
      Window {
          AreaCalculatorComponent,
      }
  }
  ```

  If `Window` named `CircleArea` by mistake, [`cargo cgp check`](/docs/tooling/cargo-cgp/check)
  would report this at the check:

  ```text
  error[E0277]: [CGP-E001] missing field `radius` on `Window`
  ```

- **Name the trait in a call without a receiver.** A type with an entry has the consumer trait and
  the provider trait. In a module that imports both, a call such as `App::make()` fails with
  `E0034`, `multiple applicable items in scope`. Write `<App as CanMake>::make()`, and for a
  provider `<MakeOne as Maker<App>>::make()`. A call such as `app.area()` is not affected.

## The constructs

| Construct | What it does |
| --- | --- |
| [`#[cgp_component]`](./cgp_component.md) | Turns a trait into a component |
| [`#[cgp_impl]`](./cgp_impl.md) | Writes a provider, in the form of an ordinary impl |
| [`#[cgp_provider]` and `#[cgp_new_provider]`](./cgp_provider.md) | Write a provider in the form that CGP generates |
| [`#[async_trait]`](./async_trait.md) | Lets a trait have `async fn` methods without a warning |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
