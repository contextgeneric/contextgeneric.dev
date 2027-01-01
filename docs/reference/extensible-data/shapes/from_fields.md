---
title: 'FromFields — build a value from its shape'
description: 'Build a Rust struct or enum from the list of its fields, as the last step of a generic conversion between two types with the same fields.'
sidebar_label: 'FromFields'
sidebar_position: 13
slug: /reference/traits/shape/from_fields
---

# `FromFields`

`from_fields` builds a value from its [shape](./index.md#the-shape-of-a-type), in
[Context-Generic Programming (CGP)](/docs/). With [`ToFields`](./to_fields.md), it converts between
any two types with the same fields:

```rust
use cgp::core::field::traits::{FromFields, ToFields};
use cgp::prelude::*;

#[derive(HasFields)]
pub struct ConfigFile {
    pub host: String,
    pub port: u16,
}

#[derive(HasFields)]
pub struct Endpoint {
    pub host: String,
    pub port: u16,
}

pub fn convert<Source, Target>(source: Source) -> Target
where
    Source: ToFields,
    Target: FromFields<Fields = Source::Fields>,
{
    Target::from_fields(source.to_fields())
}

pub fn endpoint(file: ConfigFile) -> Endpoint {
    convert(file)
}
```

[`#[derive(HasFields)]`](./derive_has_fields.md) implements the trait.

## Forms

```rust
pub trait FromFields: HasFields {
    fn from_fields(fields: Self::Fields) -> Self;
}
```

Import the trait from `cgp::core::field::traits`. A bound `T: FromFields` includes
[`HasFields`](./has_fields.md).

- **The list has to be complete, and in the same order.** With `port` before `host` in `Endpoint`,
  the conversion fails, since the two shapes are then different types.
- **For fields in another order, or for only some of them,** use
  [`build_from`](../casts/can_build_from.md), which goes by the names.
- **For one variant of an enum,** [`FromVariant`](../extraction/from_variant.md) is shorter.
- **There is no form for a borrowed shape,** which has no owned values to build from.

Source:
[`from_fields.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/from_fields.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
