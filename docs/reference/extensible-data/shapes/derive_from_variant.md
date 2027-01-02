---
title: '#[derive(FromVariant)] — build a variant'
description: 'Let generic code construct a variant of a Rust enum that a type parameter selects, by the name of the variant: the derive and its expansion.'
sidebar_label: '#[derive(FromVariant)]'
sidebar_position: 7
slug: /reference/derives/derive_from_variant
---

# `#[derive(FromVariant)]`

`#[derive(FromVariant)]` lets generic code construct a variant by its name. It is the part of
[`#[derive(CgpData)]`](./derive_cgp_data.md) that builds an enum, in the [derives and
shapes](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::core::field::traits::FromVariant;
use cgp::prelude::*;

pub struct Circle {
    pub radius: f64,
}

#[derive(FromVariant)]
pub enum Shape {
    Circle(Circle),
    Empty,
}

pub fn circle(radius: f64) -> Shape {
    Shape::from_variant(PhantomData::<Symbol!("Circle")>, Circle { radius })
}
```

Code that knows the variant writes `Shape::Circle(..)`. The trait
[`FromVariant`](../extraction/from_variant.md) is for code that gets the name as a type parameter,
such as an [upcast](../casts/can_upcast.md). The target of an upcast needs this derive alone.

## Forms

The derive takes no arguments. A struct is refused with ``expected `enum` ``, and a variant holds
[one unnamed field or none](./derive_cgp_data.md#variants). An empty variant is built from `Nil`.

This derive also takes an enum with explicit numbers, and one with a `Drop` impl. `CgpData` and
`ExtractField` refuse both.

A constant with the name `_tag` in the same module breaks the derive (`E0308`), which is an open
bug. Rename the constant.

## Expansion

Each variant has one impl:

```rust
impl FromVariant<Symbol!("Circle")> for Shape {
    type Value = Circle;

    fn from_variant(
        _tag: PhantomData<Symbol!("Circle")>,
        __value__: <Self as FromVariant<Symbol!("Circle")>>::Value,
    ) -> Self {
        Self::Circle(__value__)
    }
}

impl FromVariant<Symbol!("Empty")> for Shape {
    type Value = Nil;

    fn from_variant(
        _tag: PhantomData<Symbol!("Empty")>,
        _: <Self as FromVariant<Symbol!("Empty")>>::Value,
    ) -> Self {
        Self::Empty {}
    }
}
```

Source:
[`derive_from_variant.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/cgp_data/derive_from_variant.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
