---
title: '#[derive(CgpRecord)] — data derives, structs'
description: 'The derive CgpData for a Rust struct alone: fields by name, the list of all fields, and a builder that the compiler checks for missing ones.'
sidebar_label: '#[derive(CgpRecord)]'
sidebar_position: 2
slug: /reference/derives/derive_cgp_record
---

# `#[derive(CgpRecord)]`

`#[derive(CgpRecord)]` is [`#[derive(CgpData)]`](./derive_cgp_data.md) for a struct alone. It makes
the struct an [extensible record](/docs/reference/glossary#extensible-record) of [Context-Generic
Programming (CGP)](/docs/), one of the [derives and shapes](./index.md):

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(CgpRecord)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn ada() -> Person {
    Person::builder()
        .build_field(PhantomData::<Symbol!("first_name")>, "Ada".to_owned())
        .build_field(PhantomData::<Symbol!("last_name")>, "Lovelace".to_owned())
        .finalize_build()
}
```

## Forms

The derive takes no arguments, and generates the same code as `CgpData` on a struct. Write it where
the name should say that the type is a struct. An enum is refused with ``expected `struct` ``.

The page of `CgpData` has the [names of the
fields](./derive_cgp_data.md#names-of-fields-and-variants), the [wiring of an unfinished
struct](./derive_cgp_data.md#wiring-of-an-unfinished-struct), and the [structs that do not
work](./derive_cgp_data.md#errors).

Source:
[`cgp_data/record.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/cgp_data/record.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
