---
title: 'MapTypeRef — storage in a borrowed view'
sidebar_label: 'MapTypeRef'
sidebar_position: 2
slug: /reference/traits/type-level/map_type_ref
description: 'The marker trait deciding how a borrowed extractor holds each payload, by shared reference, by mutable reference, or by value, at a lifetime.'
---

# `MapTypeRef`

The marker trait deciding how a borrowed partial type holds its payloads.

:::info

### Generated machinery

**You are not expected to implement `MapTypeRef`.** Its three markers are supplied by the library,
and [`#[derive(ExtractField)]`](../shapes/derive_extract_field.md) generates the borrowed
companion that carries one. What you do with this trait is recognize its markers in an error; this
page explains what each one means and how it composes with the per-field markers. The one case for
bounding on the trait is generic code of your own over a borrowed partial type's outer marker.

:::

## Overview

In [Context-Generic Programming (CGP)](/docs/), a partial struct or enum tracks each field's state
in its type, and [`MapType`](./map_type.md) decides whether a field holds its value, nothing, or an
uninhabited type. A **borrowed** partial type needs a second decision on top: whether each payload
is held by shared reference, by mutable reference, or by value. That decision brings a lifetime with
it, which is why it needs its own trait.

**The two families compose rather than compete.** A borrowed extractor carries one outer `MapTypeRef`
marker shared across all fields and one [`MapType`](./map_type.md) marker per field, so a field's storage
is `MapType::Map<MapTypeRef::Map<'a, T>>`. [`HasExtractorRef`](../extraction/has_extractor_ref.md) fixes the outer
marker to `IsRef` and [`HasExtractorMut`](../extraction/has_extractor_mut.md) to `IsMut`, which lets a value
be matched without being moved, with the narrowing working identically.

## Definition

`MapTypeRef` carries a single generic associated type and nothing else:

```rust
pub trait MapTypeRef {
    type Map<'a, T: 'a>: 'a;
}
```

`Map<'a, T>` is a **generic associated type** over both a lifetime and a type. The `T: 'a` bound
requires the payload to outlive the borrow, and the `: 'a` bound on the result requires the storage
type to live at least as long as the borrow too. That is more machinery than
[`MapType`](./map_type.md)'s single-parameter `Map<T>`, and it makes the borrowed shape expressible
at whatever lifetime a caller has.

## Usage

**Neither the trait nor its markers is in the prelude.** Import `MapTypeRef` from
`cgp::core::field::traits`, and `IsRef`, `IsMut`, and `IsOwned` from `cgp::core::field::impls`.
Three markers implement it:

```rust
impl MapTypeRef for IsRef   { type Map<'a, T: 'a> = &'a T; }
impl MapTypeRef for IsMut   { type Map<'a, T: 'a> = &'a mut T; }
impl MapTypeRef for IsOwned { type Map<'a, T: 'a> = T; }
```

:::warning

**Nothing in CGP consumes `IsOwned`.** No derive emits it and no provider resolves against it. It is
available for a borrowed view that holds its payloads by value, and at present that view exists only
if you write the machinery yourself.

:::

## Examples

What each standard marker stores at a lifetime, and the two borrowed extractors that fix it:

```rust
use cgp::core::field::impls::{IsMut, IsOwned, IsRef};
use cgp::core::field::traits::{ExtractField, HasExtractorMut, HasExtractorRef, MapTypeRef};
use cgp::prelude::*;

pub fn by_ref<'a>(value: <IsRef as MapTypeRef>::Map<'a, String>) -> &'a String {
    value
}

pub fn by_mut<'a>(value: <IsMut as MapTypeRef>::Map<'a, String>) -> &'a mut String {
    value
}

pub fn owned<'a>(value: <IsOwned as MapTypeRef>::Map<'a, String>) -> String {
    value
}

#[derive(Debug, PartialEq)]
pub struct Circle {
    pub radius: f64,
}

#[derive(Debug, PartialEq)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[derive(Debug, PartialEq, ExtractField)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub fn demo() {
    let mut shape = Shape::Circle(Circle { radius: 1.0 });

    // The outer marker is `IsRef`, so the payload comes out as `&Circle`.
    let radius = shape
        .extractor_ref()
        .extract_field(PhantomData::<Symbol!("Circle")>)
        .map(|circle| circle.radius)
        .ok();
    assert_eq!(radius, Some(1.0));

    // The outer marker is `IsMut`, so the payload comes out as `&mut Circle`.
    if let Ok(circle) = shape
        .extractor_mut()
        .extract_field(PhantomData::<Symbol!("Circle")>)
    {
        circle.radius = 5.0;
    }
    assert_eq!(shape, Shape::Circle(Circle { radius: 5.0 }));
}
```

Neither extractor call names a marker. What the markers decide is the type the payload comes out as,
`&Circle` through `extractor_ref` and `&mut Circle` through `extractor_mut`, while the per-field
[`MapType`](./map_type.md) markers track which variants are still possible.

## When to use it

**You will recognize these markers far more often than you name them**, and recognizing them is most of
what this page is for: an error mentioning `IsRef` is telling you the value is being read through
[`extractor_ref`](../extraction/has_extractor_ref.md) rather than consumed.

- **Use [`HasExtractorRef`](../extraction/has_extractor_ref.md) or [`HasExtractorMut`](../extraction/has_extractor_mut.md)**
  rather than naming a marker. They fix the outer marker for you, and they are the constructs this trait
  serves.
- **Bound on `MapTypeRef`** only when writing generic machinery over a borrowed partial type's outer
  marker.
- **Do not select `IsOwned` expecting it to work.** Nothing in CGP consumes it.
- **Use [`MapType`](./map_type.md)** for the per-field state, which is the decision this one sits beside
  rather than replaces.
- **Use [`ToFieldsRef`](../shapes/to_fields_ref.md)** when what you want is the borrowed *shape* of a struct
  rather than a borrowed extractor. That trait solves the same problem for the record side, without
  markers.

## Under the hood

A borrowed companion enum carries the outer marker as an extra parameter alongside the per-variant
ones, and each payload slot projects through both. `cargo cgp expand` on a
`Shape { Circle(Circle), Rectangle(Rectangle) }` deriving `ExtractField` shows it:

```rust
///The borrowed partial extractor for [`Shape`].
pub enum __PartialRefShape<'__a__, __R__: MapTypeRef, __F0__: MapType, __F1__: MapType> {
    Circle(<__F0__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Circle>>),
    Rectangle(<__F1__ as MapType>::Map<<__R__ as MapTypeRef>::Map<'__a__, Rectangle>>),
}
```

Read the nesting outward: `__R__`'s `Map<'a, T>` decides *how* the payload is held, and each
`__F__`'s `Map<…>` decides *whether* it is there at all. Fixing `__R__` to `IsRef` gives a
shared-borrow extractor; flipping an `__F__` from `IsPresent` to `IsVoid` rules that variant out.
The two axes are independent, which is why narrowing behaves identically through a borrow and
through an owned value.

The `T: 'a` bound and the `: 'a` bound on the associated type are what keep the projection
well-formed: a payload cannot be borrowed for longer than it lives, and the resulting storage type
stays valid for the whole of the borrow.

## Common mistakes

**`IsOwned` is unused by CGP.** It is a legal marker that nothing consumes, so selecting it means
writing the machinery that uses it yourself.

**The markers are not in the prelude.** Import `IsOwned`, like `IsRef` and `IsMut`, from
`cgp::core::field::impls`.

**This is not [`MapType`](./map_type.md).** One decides presence per field, the other decides ownership
across the whole borrowed view, and a generated borrowed type carries both. An error naming the wrong one
usually means the owned and borrowed forms have been crossed.

**The associated type takes a lifetime as well as a type.** A bound over it is more verbose than a
`MapType` bound, and eliding the lifetime rarely works.

**A mutable extractor cannot coexist with another borrow of the same value**, which is ordinary
borrow checking rather than anything CGP adds.

## Related constructs

- [`MapType`](./map_type.md): the per-field presence marker this composes with.
- [`HasExtractorRef`](../extraction/has_extractor_ref.md) and [`HasExtractorMut`](../extraction/has_extractor_mut.md): the two
  accessors that fix the outer marker.
- [`ExtractField`](../extraction/extract_field.md): the narrowing that works identically through a borrow.
- [`ToFieldsRef`](../shapes/to_fields_ref.md): the record side's answer to the same problem.
- [`HasFieldsRef`](../shapes/has_fields_ref.md): the borrowed shape it produces.
- [`#[derive(ExtractField)]`](../shapes/derive_extract_field.md): generates the borrowed companion.
- [Type-level lists](../../type-level/index.md): the `Either`/`Void` chain underneath.

The ideas behind it:

- [Extensible variants](/docs/concepts/extensible-variants): matching a variant without consuming the
  value.

## Source

- [`map_type_ref.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/map_type_ref.rs):
  the trait
- [`impls/map_type_ref.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/map_type_ref.rs):
  `IsRef`, `IsMut`, `IsOwned`

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
