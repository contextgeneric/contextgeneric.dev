---
title: 'UseDelegatedType — a type from a table'
description: 'The CGP provider that looks the concrete type behind an abstract type up in a table whose values are types.'
sidebar_label: 'UseDelegatedType'
sidebar_position: 5
slug: /reference/providers/use_delegated_type
---

# `UseDelegatedType`

`UseDelegatedType<Table>` is a [provider](/docs/reference/glossary#provider) of [Context-Generic
Programming (CGP)](/docs/) that looks an [abstract type](./index.md) up in a table of types. The
values in `Table` are the types themselves, and not providers.

```rust
use cgp::core::types::{TypeProviderComponent, UseDelegatedType};
use cgp::prelude::*;

pub struct ScalarTag;
pub struct NameTag;

pub struct AppTypes;

delegate_components! {
    AppTypes {
        ScalarTag: f64,
        NameTag: String,
    }
}

pub struct App;

delegate_components! {
    App {
        TypeProviderComponent: UseDelegatedType<AppTypes>,
    }
}
```

`App` has the type `f64` for `ScalarTag`, and `String` for `NameTag`.

For types that several contexts share, prefer [a table of `type`
statements](./index.md#types-that-several-contexts-share). The compiler refuses a wrong key there.
It does not check the keys in `AppTypes`.

## Forms

```rust
pub struct UseDelegatedType<Components>(pub PhantomData<Components>);
```

- **For [`HasType`](./has_type.md),** as above, the keys of the table are the tags.
- **For a [`#[cgp_type]`](./cgp_type.md) trait,** the keys are those of the abstract types, such as
  `ScalarTypeProviderComponent`. The provider then needs the alias
  [`WithDelegatedType`](../wiring/with_delegated_type.md), and fails without it (`E0277`).

A type that the table lacks is missing in the context too, and a
[check](../checking/check_components.md) reports it.

Source:
[`use_delegated_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-type/src/impls/use_delegated_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
