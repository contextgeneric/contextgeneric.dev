---
title: 'Dependencies of an implementation'
description: 'State what a CGP implementation needs from its context and what its trait promises to callers: #[uses], #[use_provider], #[extend], and more.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Dependencies

An implementation in [Context-Generic Programming (CGP)](/docs/) is written for many types at once.
The attributes on this page state what it needs from such a type, and what its trait promises to the
code that calls it.

## Example

A floor plan shows each room smaller than it is. `ScaledArea` takes the area from another provider,
named `Inner`, and applies the scale of the plan. `carpet_cost` needs the area of the room, however
it is calculated:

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

#[cgp_impl(new ScaledArea<Inner>)]
#[use_provider(Inner: AreaCalculator)]
impl<Inner> AreaCalculator {
    fn area(&self, #[implicit] scale: f64) -> f64 {
        Inner::area(self) * scale * scale
    }
}

#[cgp_fn]
#[uses(CanCalculateArea)]
pub fn carpet_cost(&self, #[implicit] price: f64) -> f64 {
    self.area() * price
}
```

`Room` has the fields, and chooses the two providers:

```rust
#[derive(HasField)]
pub struct Room {
    pub width: f64,
    pub height: f64,
    pub scale: f64,
    pub price: f64,
}

delegate_components! {
    Room {
        AreaCalculatorComponent: ScaledArea<RectangleArea>,
    }
}
```

A room of 2 by 3 on the plan, with a scale of 2 and a price of 10, has an area of 24 and a
`carpet_cost()` of 240.

## Needs and promises

Code that calls `carpet_cost` names the trait `CarpetCost`, and nothing else:

```rust
fn print_cost<T: CarpetCost>(room: &T) {
    println!("{}", room.carpet_cost());
}
```

`#[uses(CanCalculateArea)]` is a need of the implementation, and stands on its impl alone. The
signature of `print_cost` does not mention it, and `print_cost` cannot call `room.area()`. A later
need of `carpet_cost` affects only the types that lack it. [Impl-side
dependencies](/docs/concepts/impl-side-dependencies) explains what this changes in a larger program.

With `#[extend(CanCalculateArea)]` in its place, the trait itself promises the area. `print_cost`
may then call `room.area()` too. Each caller can rely on the promise. Taking it back later can
therefore break code that you do not know.

## The context and the inner provider

`self.area()` and `Inner::area(self)` are different calls. The first one asks the
[context](/docs/reference/glossary#context), which is `Room` here, and goes to the provider in its
table. The second one goes to the provider that `ScaledArea` has as its parameter, and passes the
context on.

Inside `ScaledArea`, only the second call works. The provider in the table is `ScaledArea` itself,
so `self.area()` would lead back to the same method. [Higher-order
providers](/docs/concepts/higher-order-providers) shows what you can build from such wrappers.

## When to use it

These attributes are for the needs of an implementation:

| The body needs | Write |
| --- | --- |
| A value from a field | [`#[implicit]`](../fields/implicit.md) on an argument |
| A type of the context, such as its error type | [`#[use_type(..)]`](../abstract-types/use_type.md) |
| A method of the context | [`#[uses(..)]`](./uses.md) |
| A certain provider, or one that is a parameter | [`#[use_provider(..)]`](./use_provider.md) |
| A bound on any other type, as `Scalar: Mul` | A `where` clause |
| A type that only the field decides, and no caller names | [`#[impl_generics(..)]`](./impl_generics.md) |

Two more are for the callers of the trait:

| Callers should | Write |
| --- | --- |
| Get another trait together with this one | [`#[extend(..)]`](./extend.md) |
| Meet a condition on a parameter when they name the trait | [`#[extend_where(..)]`](./extend_where.md) |

Start with a need, and turn it into a promise when a caller asks for it.

## Rules for the group

- **No import:** the macro above the attribute reads it. On an item without such a macro, the error
  is ``cannot find attribute `uses` in this scope``.
- **Each attribute has its own macros:**

  | Attribute | [`#[cgp_fn]`](../functions/cgp_fn.md), [`#[cgp_module]`](../functions/cgp_module.md) | [`#[cgp_impl]`](../components/cgp_impl.md) | [`#[cgp_component]`](../components/cgp_component.md) |
  | --- | --- | --- | --- |
  | `#[uses]` | Yes | Yes | No |
  | `#[use_provider]` | Yes | Yes | No |
  | `#[extend]` | Yes | No | Yes |
  | `#[extend_where]` | Yes | No | No |
  | `#[impl_generics]` | Yes | No | No |

- **Lists:** each attribute takes a list, as `#[uses(CanCalculateArea, Clone)]`, and can be
  repeated.
- **Traits of Rust work too,** as in `#[uses(Display)]` and `#[extend(Clone)]`.
- **A missing attribute has its own message.** Without `#[uses]` on `carpet_cost`, [`cargo cgp
  check`](/docs/tooling/cargo-cgp/check) reports:

  ```text
  error[E0599]: [CGP-E030] the trait `CanCalculateArea` is used but not declared as a dependency
  ```

  The compile-errors page has [the message for each kind of
  dependency](../errors.md#using-something-you-did-not-declare).

## The constructs

| Construct | What it does |
| --- | --- |
| [`#[uses]`](./uses.md) | Asks the context for a trait, without telling callers |
| [`#[use_provider]`](./use_provider.md) | Asks for a provider trait of an inner provider |
| [`#[extend]`](./extend.md) | Adds a supertrait, which callers get too |
| [`#[extend_where]`](./extend_where.md) | Adds a `where` clause to the generated trait |
| [`#[impl_generics]`](./impl_generics.md) | Adds a parameter to the generated impl alone |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
