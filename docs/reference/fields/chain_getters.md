---
title: 'ChainGetters — a field inside a field'
description: 'The CGP provider that applies a list of getters one after the other, so that an argument or a getter trait reads a field of a nested struct.'
sidebar_label: 'ChainGetters'
sidebar_position: 9
slug: /reference/providers/chain_getters
---

# `ChainGetters`

`ChainGetters<Getters>` is the [provider](/docs/reference/glossary#provider) of [Context-Generic
Programming (CGP)](/docs/) that reads a [field](./index.md) inside another field. Each getter of the
list reads from what the one before it returned.

```rust
use cgp::core::field::impls::{ChainGetters, CopyField, UseField};
use cgp::prelude::*;

type ConfigPort = ChainGetters<Product![
    UseField<Symbol!("config")>,
    UseField<Symbol!("port")>,
]>;

#[cgp_fn]
pub fn port(&self, #[implicit(CopyField<ConfigPort>)] port: u16) -> u16 {
    port
}

#[derive(HasField)]
pub struct Config {
    pub port: u16,
}

#[derive(HasField)]
pub struct App {
    pub config: Config,
}
```

`app.port()` returns `app.config.port`. When the body needs the `config` too, read it in an argument
of its own, and [the port from it](./implicit.md#a-field-of-another-argument).

## Forms

```rust
pub struct ChainGetters<Getters>(pub PhantomData<Getters>);
```

The list is a [`Product!`](../type-level/product.md) of any [`FieldGetter`](./field_getter.md)s,
such as [`UseField`](./use_field.md), [`UseFieldRef`](./use_field_ref.md), or another chain.

- **In an [`#[implicit]`](./implicit.md#getters) argument,** a `&T` takes the chain itself. An owned
  value takes it inside [`CopyField`](./copy_field.md) or [`CloneField`](./clone_field.md).
- **In the table of a type with a [`#[cgp_getter]`](./cgp_getter.md),** it needs
  [`WithProvider`](../wiring/with_provider.md), as `PortGetterComponent: WithProvider<ConfigPort>`.

## Errors

**The chain without `WithProvider`.** A check of the table fails.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says that the chain "is not a provider of" the
getter, and names the form to write.

**A `&mut self` getter.** This is an open bug. A chain cannot write, and the check fails with
`E0277`. Write the getter by hand, with the body `&mut self.config.port`.

Source:
[`chain.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/chain.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
