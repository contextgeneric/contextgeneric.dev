---
title: 'TransformMapDefault — fill in defaults'
description: 'The type behind finalize_with_default, which says how a field in each state becomes a set field of a Rust struct, and how to write another.'
sidebar_label: 'TransformMapDefault'
sidebar_position: 7
slug: /reference/traits/optional/transform_map_default
---

# `TransformMapDefault`

`TransformMapDefault` says how each [missing field](./index.md) gets its default, in
[Context-Generic Programming (CGP)](/docs/).
[`finalize_with_default`](./can_finalize_with_default.md) uses it, and you name it only in an
operation of your own, such as one that fills the missing fields and goes on with the builder:

```rust
use cgp::core::field::impls::IsPresent;
use cgp::core::field::traits::TransformMapFields;
use cgp::extra::field::impls::TransformMapDefault;

pub fn fill<Partial>(partial: Partial) -> Partial::Output
where
    Partial: TransformMapFields<TransformMapDefault, IsPresent>,
{
    partial.transform_map_fields()
}
```

## Forms

```rust
pub struct TransformMapDefault;
```

Import it from `cgp::extra::field::impls`. It implements [`TransformMap`](../maps/transform_map.md)
for each state that a field can have, and the result is always `IsPresent`:

| State before | The field gets | Needs `Default` |
| --- | --- | --- |
| `IsPresent` | Its value | no |
| `IsNothing` | The default | yes |
| `IsOptional` | Its value, or the default for a `None` | yes |

The type of the field decides about the last row, and not what the `Option` holds. So an optional
builder needs a `Default` for every field.

To fill the fields from another source, write a type of your own with these impls. The page of
[`TransformMap`](../maps/transform_map.md) has the trait.

Source:
[`build_default.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-field-extra/src/impls/build_default.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
