---
title: 'CanBuildFrom — fill a struct from another'
description: 'Move all fields of one Rust struct into the builder of another, by their names and without a line for each: the call, the derives, and the errors.'
sidebar_label: 'CanBuildFrom'
sidebar_position: 4
slug: /reference/traits/casting/can_build_from
---

# `CanBuildFrom`

`build_from` moves every field of a struct into an unfinished one. It is the
[cast](./index.md) for structs in [Context-Generic Programming (CGP)](/docs/):

```rust
use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Position {
    pub x: f64,
    pub y: f64,
}

#[derive(CgpData)]
pub struct Label {
    pub text: String,
}

#[derive(CgpData)]
pub struct Marker {
    pub x: f64,
    pub y: f64,
    pub text: String,
}

pub fn marker(position: Position, label: Label) -> Marker {
    Marker::builder()
        .build_from(position)
        .build_from(label)
        .finalize_build()
}
```

## Forms

```rust
pub trait CanBuildFrom<Source> {
    type Output;

    fn build_from(self, source: Source) -> Self::Output;
}
```

Import the trait from `cgp::core::field::impls`. CGP implements it for every builder that can take
the fields. The call is on the builder, and returns a builder again. You can therefore combine it
with [`build_field`](../builder-traits/build_field.md), for a field that no source has, and with
[`finalize_with_default`](../optional-fields/can_finalize_with_default.md).

**Every field of the source is moved.** When the target lacks one, the call does not compile, so no
field is lost without an error.

[`CgpData`](../shapes/derive_cgp_data.md) has more than the call needs:

| Struct | Needs |
| --- | --- |
| The source | [`HasFields`](../shapes/derive_has_fields.md) and [`BuildField`](../shapes/derive_build_field.md) |
| The target | `BuildField` |

The fields of tuple structs match by position.

## Errors

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the field that does not fit:

| The source | The error |
| --- | --- |
| Has a field `name`, which `Marker` lacks | ``missing field `name` on `Marker` `` |
| Is a second `Label` | ``field `text` of `Marker` is already set`` |
| Derives `BuildField` alone | `` `Label` does not implement `HasFields` `` |
| Has a `text` of the type `u8` | ``associated type `Value` of `BuildField` on `__PartialMarker<..>` is `String`, but `u8` is required`` |

The last message names no field. Look for the one of the source that has the second type. rustc can
also name the private trait `FieldsBuilder`, which walks the fields of the source.

An [optional builder](../optional-fields/index.md) takes no whole struct, because `build_from` needs
fields that are unset in the type. Call `build_from` first, and
[`to_optional`](../optional-fields/to_optional.md) after it.

Source:
[`build_from.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/build_from.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
