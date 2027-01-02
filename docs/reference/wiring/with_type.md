---
title: 'WithType — set an abstract type'
description: 'The CGP alias for WithProvider<UseType<T>>, which sets an abstract type in a wiring table, and the shorter type statement that does the same.'
sidebar_label: 'WithType'
sidebar_position: 7
slug: /reference/providers/with_type
---

# `WithType`

`WithType<T>` sets an [abstract type](../abstract-types/index.md) to `T`, in a [table](./index.md)
of [Context-Generic Programming (CGP)](/docs/):

```rust
use cgp::core::types::WithType;
use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

pub struct App;

delegate_components! {
    App {
        ScalarTypeProviderComponent: WithType<f64>,
    }
}
```

Write the [`type` statement](./delegate_components.md#the-type-statement) instead, as
`type scalar_type_provider::Scalar = f64;`. It does the same, and checks that the key is one of an
abstract type.

## Forms

```rust
pub type WithType<Type> = WithProvider<UseType<Type>>;
```

It is an alias of [`WithProvider`](./with_provider.md).
[`UseType<T>`](../abstract-types/use_type_provider.md) alone works in the same entries, and the
alias only completes the family.

Source:
[`use_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-type/src/impls/use_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
