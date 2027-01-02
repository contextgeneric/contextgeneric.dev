---
title: 'ToFields — turn a value into its shape'
description: 'Turn a Rust struct or enum into the list of its fields or its variant, by value, so that generic code can take the fields out one by one.'
sidebar_label: 'ToFields'
sidebar_position: 12
slug: /reference/traits/shape/to_fields
---

# `ToFields`

`to_fields` turns a value into its [shape](./index.md#the-shape-of-a-type), in
[Context-Generic Programming (CGP)](/docs/). It takes the value, and the fields move into the list:

```rust
use cgp::core::field::traits::ToFields;
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

#[derive(HasFields)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub fn into_parts(config: Config) -> (String, u16) {
    let Cons(host, Cons(port, Nil)) = config.to_fields();

    (host.value, port.value)
}
```

[`#[derive(HasFields)]`](./derive_has_fields.md) implements the trait.

## Forms

```rust
pub trait ToFields: HasFields {
    fn to_fields(self) -> Self::Fields;
}
```

Import the trait from `cgp::core::field::traits`. A bound `T: ToFields` includes
[`HasFields`](./has_fields.md).

- **An enum** gives a value of its [`Sum!`](../../type-level/sum.md), with the variant that it
  holds.
- **The conversion cannot fail,** and [`from_fields`](./from_fields.md) undoes it.
- **To keep the value,** call [`to_fields_ref`](./to_fields_ref.md), which borrows the fields. A
  value that `to_fields` has taken cannot be used again (`E0382`).

Source:
[`to_fields.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/to_fields.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
