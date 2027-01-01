---
title: 'WithContext — a lookup under the key'
description: 'The CGP alias for WithProvider<UseContext>, which takes an abstract type or a getter from what the context has under the key of the component.'
sidebar_label: 'WithContext'
sidebar_position: 6
slug: /reference/providers/with_context
---

# `WithContext`

`WithContext` is an alias of [`WithProvider`](./with_provider.md) in [Context-Generic Programming
(CGP)](/docs/). In a [table](./index.md), it answers a component with what the context has under the
component's key:

```rust
use cgp::core::component::WithContext;
use cgp::core::types::TypeProviderComponent;
use cgp::prelude::*;

#[cgp_type]
pub trait HasNameType {
    type Name;
}

pub struct App;

delegate_components! {
    App {
        type TypeProviderComponent = String;

        NameTypeProviderComponent: WithContext,
    }
}
```

`App` has the type `String` for every tag of [`HasType`](../abstract-types/has_type.md), and so for
the tag `NameTypeProviderComponent` too. `Name` becomes `String`.

## Forms

```rust
pub type WithContext = WithProvider<UseContext>;
```

- **For an abstract type,** the context needs `HasType` with the key as the tag, as above.
- **For a [`#[cgp_getter]`](../fields/cgp_getter.md) with one method,** it needs
  [`HasField`](../fields/has_field.md) with the key as the tag. `#[derive(HasField)]` uses the names
  of the fields, so this impl is yours to write.

Setting the type with [`type`](./delegate_components.md#the-type-statement), or the field with
[`UseField`](../fields/use_field.md), is shorter in both cases.

[`UseContext`](./use_context.md) in place of `WithContext` would ask for `HasNameType` on `App`
again, and never end (`E0275`).

Source:
[`use_context.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/use_context.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
