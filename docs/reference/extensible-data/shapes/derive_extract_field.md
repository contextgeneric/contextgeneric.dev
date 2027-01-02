---
title: '#[derive(ExtractField)] — generic enum match'
description: 'Let generic code match a Rust enum one variant at a time, with a compiler check that none is left out: the generated types and their impls.'
sidebar_label: '#[derive(ExtractField)]'
sidebar_position: 6
slug: /reference/derives/derive_extract_field
---

# `#[derive(ExtractField)]`

`#[derive(ExtractField)]` lets generic code match an enum one variant at a time. It is the part of
[`#[derive(CgpData)]`](./derive_cgp_data.md) that takes an enum apart, in the [derives and
shapes](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
use cgp::prelude::*;

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[derive(ExtractField)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub fn area(shape: Shape) -> f64 {
    match shape.to_extractor().extract_field(PhantomData::<Symbol!("Circle")>) {
        Ok(circle) => core::f64::consts::PI * circle.radius * circle.radius,
        Err(rest) => {
            let rectangle = rest
                .extract_field(PhantomData::<Symbol!("Rectangle")>)
                .finalize_extract_result();

            rectangle.width * rectangle.height
        }
    }
}
```

`rest` is a shape that cannot be a circle. After the rectangle, nothing is left, so the last step
has no error case. You seldom write such a match by hand.
[`UseDispatch`](../../enum-dispatch/index.md) and the [casts](../casts/index.md) do it for you.

## Forms

The derive takes no arguments. A struct is refused with ``expected `enum` ``, and a variant holds
[one unnamed field or none](./derive_cgp_data.md#variants).

The enum can be taken apart in three ways, and the payloads follow:

| Start | Payload of `Circle(Circle)` | Payload of an empty variant |
| --- | --- | --- |
| [`to_extractor()`](../extraction/has_extractor.md) | `Circle` | `Nil` |
| [`extractor_ref()`](../extraction/has_extractor_ref.md) | `&Circle` | `&Nil` |
| [`extractor_mut()`](../extraction/has_extractor_mut.md) | `&mut Circle` | `&mut Nil` |

The [extraction traits](../extraction/index.md) have all methods. The derive does not construct a
variant, which is the part of [`FromVariant`](./derive_from_variant.md).

## Expansion

The derive writes two more enums, with a marker for each variant. `IsPresent` keeps the payload.
`IsVoid` puts [`Void`](../../type-level/void.md) in its place, a type without values, so the variant
cannot occur:

```rust
/// The partial extractor for [`Shape`].
pub enum __PartialShape<__F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<Circle>),
    Rectangle(<__F1__ as MapType>::Map<Rectangle>),
}

/// The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
    Rectangle(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Rectangle>>),
}
```

They are as visible as `Shape`, and have none of its attributes. Each variant has an impl that is
there while its marker is `IsPresent`. A miss returns the enum with that marker at `IsVoid`:

```rust
impl<__F1__: MapType> ExtractField<Symbol!("Circle")> for __PartialShape<IsPresent, __F1__> {
    type Value = Circle;
    type Remainder = __PartialShape<IsVoid, __F1__>;

    fn extract_field(
        self,
        _tag: PhantomData<Symbol!("Circle")>,
    ) -> ::core::result::Result<
        <Self as ExtractField<Symbol!("Circle")>>::Value,
        <Self as ExtractField<Symbol!("Circle")>>::Remainder,
    > {
        match self {
            __PartialShape::Circle(__value__) => ::core::result::Result::Ok(__value__),
            __PartialShape::Rectangle(__value__) => {
                ::core::result::Result::Err(__PartialShape::Rectangle(__value__))
            }
        }
    }
}
```

With every marker at `IsVoid`, the enum has no value, and an empty `match` ends the chain:

```rust
impl FinalizeExtract for __PartialShape<IsVoid, IsVoid> {
    fn finalize_extract<__T__>(self) -> __T__ {
        match self {}
    }
}
```

`Shape` itself gets [`HasExtractor`](../extraction/has_extractor.md),
[`HasExtractorRef`](../extraction/has_extractor_ref.md), and
[`HasExtractorMut`](../extraction/has_extractor_mut.md). Each starts with every marker at
`IsPresent`.

## Errors

**A variant that is left out** is an `E0599` on the last step. rustc prints
`__PartialShape<IsVoid, IsPresent>`, where the `IsPresent` stands for the variant that is left.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names it:

```text
error[E0599]: [CGP-E050] variant `Rectangle` of `Shape` is not extracted
```

**`assert_eq!` on the result of `extract_field`** fails with `E0369`, even when `Shape` has `Debug`
and `PartialEq`. The rest has neither. Compare the `.ok()`.

**Some enums are refused,** such as one with explicit numbers. The page of
[`CgpData`](./derive_cgp_data.md#errors) has the list.

Source:
[`derive_extractor/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_data/derive_extractor)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
