---
title: 'TransformOptional — wrap in an Option'
description: 'The type behind to_optional, which says how a set or unset field of a Rust struct builder becomes an Option, and where code names it.'
sidebar_label: 'TransformOptional'
sidebar_position: 8
slug: /reference/traits/optional/transform_optional
---

# `TransformOptional`

`TransformOptional` says how a field of an unfinished struct becomes [optional](./index.md), in
[Context-Generic Programming (CGP)](/docs/). [`to_optional`](./to_optional.md) uses it. You name it
only in the bounds of generic code that does the same:

```rust
use cgp::core::field::impls::IsOptional;
use cgp::core::field::traits::TransformMapFields;
use cgp::extra::field::impls::TransformOptional;

pub fn relax<Partial>(partial: Partial) -> Partial::Output
where
    Partial: TransformMapFields<TransformOptional, IsOptional>,
{
    partial.transform_map_fields()
}
```

## Forms

```rust
pub struct TransformOptional;
```

Import it from `cgp::extra::field::impls`. It implements [`TransformMap`](../maps/transform_map.md)
for two states, and the result is always `IsOptional`:

| State before | The field gets |
| --- | --- |
| `IsPresent` | `Some` of its value |
| `IsNothing` | `None` |

The type of the field needs no trait for this. A field that is optional already has no row, so the
transform does not apply to an optional builder.

Source:
[`to_optional.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-field-extra/src/impls/to_optional.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
