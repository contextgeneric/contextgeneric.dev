---
title: 'HasOptionalBuilder — start with options'
description: 'Start to build a Rust struct whose fields can be set in any order, repeatedly, and in a loop, because the builder holds an Option for each.'
sidebar_label: 'HasOptionalBuilder'
sidebar_position: 1
slug: /reference/traits/optional/has_optional_builder
---

# `HasOptionalBuilder`

`optional_builder()` starts to build a struct whose [fields are optional](./index.md), in
[Context-Generic Programming (CGP)](/docs/). Here one field is set in a branch:

```rust
use cgp::extra::field::impls::{CanFinalizeWithDefault, HasOptionalBuilder, SetOptional};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub fn config(host: String, port: Option<u16>) -> Config {
    let mut builder = Config::optional_builder().set(PhantomData::<Symbol!("host")>, host);

    if let Some(port) = port {
        builder = builder.set(PhantomData::<Symbol!("port")>, port);
    }

    builder.finalize_with_default()
}
```

## Forms

```rust
pub trait HasOptionalBuilder {
    type Builder;

    fn optional_builder() -> Self::Builder;
}
```

Import the trait from `cgp::extra::field::impls`. Every struct that derives
[`CgpData`](../shapes/derive_cgp_data.md) has it. `optional_builder()` does the same as
`builder().to_optional()`, with [`builder`](../builder-traits/has_builder.md) and
[`to_optional`](./to_optional.md).

- **Fill it** with [`set`](./set_optional.md).
- **Read a field** as an `Option`, as in `builder.port`.
- **End it** with [`finalize_optional`](./finalize_optional.md) or
  [`finalize_with_default`](./can_finalize_with_default.md).

Source:
[`to_optional.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-field-extra/src/impls/to_optional.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
