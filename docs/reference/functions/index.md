---
title: 'Functions and modules without wiring'
description: 'Write an operation once and use it on every CGP context that has the fields it needs: #[cgp_fn], #[cgp_module], and #[blanket_trait].'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Functions and modules

The constructs on this page define an operation that has one implementation. In [Context-Generic
Programming (CGP)](/docs/), every type with the fields and traits that the operation needs then has
it as a method, and nothing has to be wired.

## Example

`rectangle_area` reads two fields of the type that it is called on. `scaled_rectangle_area` builds
on it, and reads a third:

```rust
use cgp::prelude::*;

#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

#[cgp_fn]
#[uses(RectangleArea)]
pub fn scaled_rectangle_area(&self, #[implicit] scale_factor: f64) -> f64 {
    self.rectangle_area() * scale_factor * scale_factor
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
}
```

`Rectangle` has the three fields, so it has both methods. The arguments with `#[implicit]` are not
part of the call:

```rust
pub fn main() {
    let rectangle = Rectangle { width: 2.0, height: 3.0, scale_factor: 2.0 };

    println!("{}", rectangle.rectangle_area());
    println!("{}", rectangle.scaled_rectangle_area());
}
```

```text
6
24
```

## One implementation for every context

[`#[cgp_fn]`](./cgp_fn.md) turns `rectangle_area` into a trait, `RectangleArea`, with an impl for
every type that has the two fields. That type is the [context](/docs/reference/glossary#context) of
the call. The needs of the function stand on the impl and not on the trait. Code that calls
`scaled_rectangle_area` therefore names `ScaledRectangleArea` alone, and does not repeat the three
fields. [Impl-side dependencies](/docs/concepts/impl-side-dependencies) explains what this changes
in larger programs.

## Functions that share a struct

Several functions often work on one struct, and the struct can have a field whose type the context
chooses. With one `#[cgp_fn]` for each function, such a struct needs a type parameter that every
signature repeats. A [CGP module](./cgp_module.md) writes the type once:

```rust
#[cgp_type]
pub trait HasCurrencyType {
    type Currency;
}

#[cgp_module]
#[use_type(HasCurrencyType.Currency)]
pub mod prices {
    use super::HasCurrencyType;

    pub struct Price {
        pub currency: Currency,
        pub cents: u64,
    }

    pub fn with_tax(&self, #[implicit] tax_percent: u64, price: Price) -> Price {
        Price { cents: price.cents + price.cents * tax_percent / 100, ..price }
    }
}
```

A `Shop` that chooses `String` as its currency, and has a field `tax_percent`, can call `with_tax`.
Its prices have the type `Price<Shop>`. [CGP modules](/docs/concepts/cgp-modules) explains what the
macro makes of such a struct, and how other generic code uses it.

## When to use it

Start an operation as a `#[cgp_fn]`, and take another construct when you need one of these:

| You need | Use |
| --- | --- |
| One operation that reads fields or calls other operations | [`#[cgp_fn]`](./cgp_fn.md) |
| Several functions around a struct with types of the context | [`#[cgp_module]`](./cgp_module.md) |
| A short name for several traits, or a method on top of a trait | [`#[blanket_trait]`](./blanket_trait.md) |
| Several implementations, of which each context chooses one | [`#[cgp_component]`](../components/cgp_component.md) |

A function can become a component later. The trait keeps its name and its method, so the calls stay
as they are. A function that reads no context at all can stay a plain Rust function.

## Rules for the group

- **Imports:** `#[cgp_fn]`, `#[cgp_module]`, and their attributes are in the prelude.
  `#[blanket_trait]` is in `cgp::core::macros`. To call an operation from another module, import its
  trait, as with any Rust trait.
- **A missing field appears at the first call.** Nothing is wired, so
  [`check_components!`](../checking/check_components.md) has nothing to check. On a struct without
  `height`, [`cargo cgp check`](/docs/tooling/cargo-cgp/check) reports the call:

  ```text
  error[E0599]: [CGP-E003] missing field `height` on `Square`
  ```

  A library may have no such call. It can ask for the trait in a function of its own, such as a
  test:

  ```rust
  fn check<Context: ScaledRectangleArea>() {}

  #[test]
  fn rectangle_can_scale() {
      check::<Rectangle>();
  }
  ```

- **The name of the trait is a name of the module.** `fn send` or `mod send` gives a trait `Send`,
  which hides the `Send` of Rust there. A bound `T: Send` below it then means the new trait. Name
  the trait yourself, as `#[cgp_fn(CanSend)]`.

## The constructs

| Construct | What it does |
| --- | --- |
| [`#[cgp_fn]`](./cgp_fn.md) | Turns a function into a method of every context that has what it needs |
| [`#[cgp_module]`](./cgp_module.md) | Does the same for the functions of a module, with the types that they share |
| [`#[generics]`](./generics.md) | Gives all functions and types of a CGP module a common parameter |
| [`#[bounds]`](./bounds.md) | Promises a trait, such as `Clone`, on a type of a CGP module |
| [`#[blanket_trait]`](./blanket_trait.md) | Implements a trait for every type that has its supertraits |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
