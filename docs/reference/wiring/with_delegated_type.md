---
title: 'WithDelegatedType — types from a table'
description: 'The CGP alias for WithProvider<UseDelegatedType<Table>>, which looks abstract types up in a table of plain types, and the newer form for shared types.'
sidebar_label: 'WithDelegatedType'
sidebar_position: 10
slug: /reference/providers/with_delegated_type
---

# `WithDelegatedType`

`WithDelegatedType<Table>` looks [abstract types](../abstract-types/index.md) up in a second table,
whose values are the types themselves. It stands in the [table](./index.md) of a context in
[Context-Generic Programming (CGP)](/docs/):

```rust
use cgp::core::types::WithDelegatedType;
use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_type]
pub trait HasIndexType {
    type Index;
}

delegate_components! {
    new AppTypes {
        ScalarTypeProviderComponent: f64,
        IndexTypeProviderComponent: usize,
    }
}

pub struct App;

delegate_components! {
    App {
        [ScalarTypeProviderComponent, IndexTypeProviderComponent]: WithDelegatedType<AppTypes>,
    }
}
```

`App` has `f64` as its `Scalar`, and `usize` as its `Index`.

In new code, write [`type` statements into the shared
table](../abstract-types/index.md#types-that-several-contexts-share), and name that table in the
entry. The compiler then refuses a key that is not one of an abstract type.

## Forms

```rust
pub type WithDelegatedType<Components> = WithProvider<UseDelegatedType<Components>>;
```

The keys of the table are those of the abstract types. Its values are plain types, and not `type`
statements. With `type scalar_type_provider::Scalar = f64;` in `AppTypes`, `Scalar` would become the
provider `UseType<f64>`, and not `f64`.

The alias of [`WithProvider`](./with_provider.md) is the form for a `#[cgp_type]` trait.
[`UseDelegatedType`](../abstract-types/use_delegated_type.md) alone serves only
[`HasType`](../abstract-types/has_type.md).

A type that the table lacks is found by a [check](../checking/check_components.md). [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) then reports ``the abstract type `Index` of `HasIndexType` is
not bound in provider `AppTypes` ``.

Source:
[`use_delegated_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-type/src/impls/use_delegated_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
