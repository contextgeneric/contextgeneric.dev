---
title: 'WithFieldRef — borrow a field as another type'
description: 'The CGP alias for WithProvider<UseFieldRef<Tag, Value>>, for a getter that returns &Value while the context stores a type with AsRef<Value>.'
sidebar_label: 'WithFieldRef'
sidebar_position: 9
slug: /reference/providers/with_field_ref
---

# `WithFieldRef`

`WithFieldRef<Tag, Value>` lets a getter return `&Value` from a field of another type that
implements `AsRef<Value>`. It stands in a [table](./index.md) of [Context-Generic Programming
(CGP)](/docs/):

```rust
use cgp::core::field::impls::WithFieldRef;
use cgp::prelude::*;

pub struct Config {
    pub port: u16,
}

#[cgp_getter]
pub trait HasConfig {
    fn config(&self) -> &Config;
}

#[derive(HasField)]
pub struct App {
    pub config: Box<Config>,
}

delegate_components! {
    App {
        ConfigGetterComponent: WithFieldRef<Symbol!("config"), Config>,
    }
}
```

`app.config()` returns the `&Config` inside the box. [`UseField`](../fields/use_field.md) would fail
here, since the field is a `Box<Config>` and not a `Config` (`E0271`).

## Forms

```rust
pub type WithFieldRef<Tag, Value> = WithProvider<UseFieldRef<Tag, Value>>;
```

`Tag` names the field, and `Value` is the type that the getter returns a reference to. The trait is
a [`#[cgp_getter]`](../fields/cgp_getter.md) with one method. A getter with `&mut self` also needs
`AsMut<Value>` on the field.

The alias of [`WithProvider`](./with_provider.md) is the form for a table.
[`UseFieldRef`](../fields/use_field_ref.md) alone fails there (`E0277`).

`Value` is a sized type, so `WithFieldRef<Symbol!("name"), str>` fails. For a getter that returns
`&str` from a `String`, use `UseField`.

Source:
[`use_ref.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/use_ref.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
