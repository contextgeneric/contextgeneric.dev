---
title: 'MapTypeRef — shared or mutable payloads'
description: 'The trait of the markers IsRef and IsMut, which say whether a borrowed Rust enum gives its payloads as shared or as mutable references.'
sidebar_label: 'MapTypeRef'
sidebar_position: 4
slug: /reference/traits/type-level/map_type_ref
---

# `MapTypeRef`

`MapTypeRef` is the trait of two [markers](./index.md) that say how a borrowed extractor holds its
payloads, in [Context-Generic Programming (CGP)](/docs/).
[`#[derive(ExtractField)]`](../shapes/derive_extract_field.md) writes the type that has such a
marker, and you meet it in errors:

```rust
use cgp::core::field::impls::{IsMut, IsRef};
use cgp::core::field::traits::MapTypeRef;

pub type Shared<'a> = <IsRef as MapTypeRef>::Map<'a, String>; // &'a String
pub type Mutable<'a> = <IsMut as MapTypeRef>::Map<'a, String>; // &'a mut String
```

## Forms

```rust
pub trait MapTypeRef {
    type Map<'a, T: 'a>: 'a;
}
```

Import the trait from `cgp::core::field::traits`, and the markers from `cgp::core::field::impls`.

| Marker | Stands in the type of | Stores |
| --- | --- | --- |
| `IsRef` | [`extractor_ref()`](../extraction/has_extractor_ref.md) | `&'a T` |
| `IsMut` | [`extractor_mut()`](../extraction/has_extractor_mut.md) | `&'a mut T` |

A borrowed extractor has one of them for all variants, and a [`MapType`](./map_type.md) marker for
each variant. In `__PartialRefDownload<'_, IsRef, IsVoid, IsPresent>`, the payloads are shared
references, and the first variant is ruled out.

Source:
[`map_type_ref.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/map_type_ref.rs),
and [the
markers](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/map_type_ref.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
