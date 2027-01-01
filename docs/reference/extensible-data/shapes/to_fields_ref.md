---
title: 'ToFieldsRef — borrow a value as its shape'
description: 'Read all fields of a Rust struct, or the variant of an enum, from generic code that does not take the value: the method and its lifetime.'
sidebar_label: 'ToFieldsRef'
sidebar_position: 14
slug: /reference/traits/shape/to_fields_ref
---

# `ToFieldsRef`

`to_fields_ref` borrows a value as its [shape](./index.md#the-shape-of-a-type), in [Context-Generic
Programming (CGP)](/docs/). Each entry of the list holds a reference, and the value stays where it
is:

```rust
use cgp::core::field::traits::ToFieldsRef;
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

#[derive(HasFields)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub fn address(config: &Config) -> String {
    let Cons(host, Cons(port, Nil)) = config.to_fields_ref();

    format!("{}:{}", host.value, port.value)
}
```

[`#[derive(HasFields)]`](./derive_has_fields.md) implements the trait. A walk over the fields of any
struct is in [the example](./index.md#example) of the group.

## Forms

```rust
pub trait ToFieldsRef: HasFieldsRef {
    fn to_fields_ref<'a>(&'a self) -> Self::FieldsRef<'a>
    where
        Self: 'a;
}
```

Import the trait from `cgp::core::field::traits`. A bound `T: ToFieldsRef` includes
[`HasFieldsRef`](./has_fields_ref.md), and not [`HasFields`](./has_fields.md).

- **In generic code, name the lifetime** of the borrow, as in `value: &'a T` with a bound on
  `T::FieldsRef<'a>`. A bound [for every lifetime](./has_fields_ref.md#errors) refuses a type that
  holds a reference, unless the reference is `'static`.
- **To move the fields out,** call [`to_fields`](./to_fields.md).

Source:
[`to_fields.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/to_fields.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
