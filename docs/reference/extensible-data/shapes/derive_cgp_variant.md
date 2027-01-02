---
title: '#[derive(CgpVariant)] — data derives, enums'
description: 'The derive CgpData for a Rust enum alone: the list of all variants, a constructor for each by its name, and a match that the compiler checks.'
sidebar_label: '#[derive(CgpVariant)]'
sidebar_position: 3
slug: /reference/derives/derive_cgp_variant
---

# `#[derive(CgpVariant)]`

`#[derive(CgpVariant)]` is [`#[derive(CgpData)]`](./derive_cgp_data.md) for an enum alone. It makes
the enum an [extensible variant](/docs/reference/glossary#extensible-variant) of [Context-Generic
Programming (CGP)](/docs/), one of the [derives and shapes](./index.md):

```rust
use cgp::core::field::impls::CanDowncast;
use cgp::prelude::*;

#[derive(CgpVariant)]
pub enum Value {
    Number(u64),
    Text(String),
}

#[derive(CgpVariant)]
pub enum Number {
    Number(u64),
}

pub fn is_number(value: Value) -> bool {
    value.downcast(PhantomData::<Number>).is_ok()
}
```

## Forms

The derive takes no arguments, and generates the same code as `CgpData` on an enum. Write it where
the name should say that the type is an enum. A struct is refused with ``expected `enum` ``.

The page of `CgpData` has the [variants that are accepted](./derive_cgp_data.md#variants), the
[names](./derive_cgp_data.md#names-of-fields-and-variants), and the [enums that do not
work](./derive_cgp_data.md#errors).

Source:
[`cgp_data/variant.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/cgp_data/variant.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
