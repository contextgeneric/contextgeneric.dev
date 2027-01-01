---
title: 'TransformMapFields — change every field'
description: 'Apply a rule to every field of an unfinished Rust struct in one call, for one struct or for any struct: the call, the bound, and the errors.'
sidebar_label: 'TransformMapFields'
sidebar_position: 2
slug: /reference/traits/type-level/transform_map_fields
---

# `TransformMapFields`

`transform_map_fields` applies a [`TransformMap`](./transform_map.md) to every field of a
[builder](../builder-traits/index.md), as the [maps over fields](./index.md) do in [Context-Generic
Programming (CGP)](/docs/). This function trims all fields of any struct that holds only text:

```rust
use cgp::core::field::impls::IsPresent;
use cgp::core::field::traits::{FinalizeBuild, IntoBuilder, TransformMap, TransformMapFields};

pub struct Trim;

impl TransformMap<IsPresent, IsPresent, String> for Trim {
    fn transform_mapped(value: String) -> String {
        value.trim().to_owned()
    }
}

pub fn trimmed<T, Partial>(value: T) -> T
where
    T: IntoBuilder<Builder: TransformMapFields<Trim, IsPresent, Output = Partial>>,
    Partial: FinalizeBuild<Target = T>,
{
    value.into_builder().transform_map_fields().finalize_build()
}
```

## Forms

```rust
pub trait TransformMapFields<Transform, TargetMap> {
    type Output;

    fn transform_map_fields(self) -> Self::Output;
}
```

Import the trait from `cgp::core::field::traits`. CGP implements it for the builder of every struct
that derives [`CgpData`](../shapes/derive_cgp_data.md), or both `HasFields` and `BuildField`.
`Transform` is the type with the impls of `TransformMap`, and `TargetMap` the
[state](./index.md#how-a-field-is-stored) of every field after the call. `Output` is a builder, and
[`finalize_build`](../builder-traits/finalize_build.md) ends it when that state is `IsPresent`.

**The fields are changed from the last to the first.** This matters only for a change that also does
something else, such as to write a log.

To change a single field, use [`UpdateField`](../builder-traits/update_field.md).

## Errors

**rustc cannot find the two parameters by itself.** Where no bound names them, the plain call fails
with `E0283` or `E0282`, `type annotations needed`. Name them on the trait:

```rust
TransformMapFields::<Trim, IsPresent>::transform_map_fields(contact.into_builder())
```

**An extractor is refused.** The variants of an enum cannot be changed in this way. The `E0277`
names a private trait, `TransformMapFieldsImpl`.

**A field without a fitting impl** has [its own error](./transform_map.md#errors).

Source:
[`transform_map.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/transform_map.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
