---
title: 'CanFinalizeWithDefault — finish with defaults'
description: 'Finish a Rust struct whose build left fields out, with the Default of each missing field, and why a type without Default can stop it.'
sidebar_label: 'CanFinalizeWithDefault'
sidebar_position: 5
slug: /reference/traits/optional/can_finalize_with_default
---

# `CanFinalizeWithDefault`

`finalize_with_default` ends a build and gives each [missing field](./index.md) the default of its
type, in [Context-Generic Programming (CGP)](/docs/):

```rust
use cgp::core::field::traits::{BuildField, HasBuilder};
use cgp::extra::field::impls::CanFinalizeWithDefault;
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub fn config(host: String) -> Config {
    Config::builder()
        .build_field(PhantomData::<Symbol!("host")>, host)
        .finalize_with_default()
}
```

The `port` is 0, the default of a `u16`. An `impl Default for Config` with another port changes
nothing.

## Forms

```rust
pub trait CanFinalizeWithDefault {
    type Output;

    fn finalize_with_default(self) -> Self::Output;
}
```

Import the trait from `cgp::extra::field::impls`. It works on both kinds of builder, and they differ
in the fields that need a `Default`:

| Started with | Needs a `Default` |
| --- | --- |
| [`builder()`](../builder-traits/has_builder.md) | The fields that are not set |
| [`optional_builder()`](./has_optional_builder.md) or [`to_optional()`](./to_optional.md) | Every field, set or not |

## Errors

**A type without a `Default`** gives an `E0599` that names neither the field nor its type. In this
`Server`, a `Port` has none:

```rust
pub struct Port(pub u16);

#[derive(CgpData)]
pub struct Server {
    pub host: String,
    pub port: Port,
}

pub fn server(host: String) -> Server {
    Server::builder()
        .build_field(PhantomData::<Symbol!("host")>, host)
        .finalize_with_default()
}
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says that `Port` lacks `Default`. Set such a
field with `build_field`, on a builder from `builder()`. On an optional builder, setting it does not
help.

Source:
[`build_default.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-field-extra/src/impls/build_default.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
