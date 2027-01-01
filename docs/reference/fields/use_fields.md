---
title: 'UseFields — one field for each method'
description: 'The CGP provider for a getter component whose methods have the names of the fields. It is the only ready-made one for a getter with several methods.'
sidebar_label: 'UseFields'
sidebar_position: 7
slug: /reference/providers/use_fields
---

# `UseFields`

`UseFields` is the [provider](/docs/reference/glossary#provider) of [Context-Generic Programming
(CGP)](/docs/) that reads, for each method of a [`#[cgp_getter]`](./cgp_getter.md), the
[field](./index.md) with the name of the method.

```rust
use cgp::core::component::UseFields;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasAddress {
    fn host(&self) -> &str;
    fn port(&self) -> u16;
}

#[derive(HasField)]
pub struct App {
    pub host: String,
    pub port: u16,
}

delegate_components! {
    App {
        AddressGetterComponent: UseFields,
    }
}
```

It is the only ready-made provider for a getter with several methods. If each of your types would
name it, use [`#[cgp_auto_getter]`](./cgp_auto_getter.md), which needs no table. For one field with
another name, give that method a trait of its own, and name [`UseField`](./use_field.md).

## Forms

```rust
pub struct UseFields;
```

It has no parameters, and comes from `cgp::core::component`. The return types are [those of the
getter macros](./cgp_auto_getter.md#return-types).

Source:
[`use_fields.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/use_fields.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
