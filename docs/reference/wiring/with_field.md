---
title: 'WithField — the value or type of a field'
description: 'The CGP alias for WithProvider<UseField<Tag>>, which gives an abstract type the type of a field, and reads the field for a getter.'
sidebar_label: 'WithField'
sidebar_position: 8
slug: /reference/providers/with_field
---

# `WithField`

`WithField<Tag>` gives an [abstract type](../abstract-types/index.md) the type of a field, in a
[table](./index.md) of [Context-Generic Programming (CGP)](/docs/):

```rust
use cgp::core::field::impls::WithField;
use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[derive(HasField)]
pub struct Window {
    pub width: f32,
    pub height: f32,
}

delegate_components! {
    Window {
        ScalarTypeProviderComponent: WithField<Symbol!("width")>,
    }
}
```

The `Scalar` of `Window` is `f32`, and it changes with the field.

## Forms

```rust
pub type WithField<Tag> = WithProvider<UseField<Tag>>;
```

`Tag` names the field, as [`Symbol!("width")`](../type-level/symbol.md), or
[`Index<0>`](../type-level/index_type.md) in a tuple struct. The alias of
[`WithProvider`](./with_provider.md) works for two kinds of traits:

- **An abstract type,** as above. [`UseField`](../fields/use_field.md) alone does not work there
  (`E0277`).
- **A [`#[cgp_getter]`](../fields/cgp_getter.md) with one method,** which then reads the field. Use
  the shorter `UseField<Tag>` for it, which does the same.

Source:
[`use_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/use_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
