---
title: 'UseFieldRef — a field through AsRef'
description: 'The CGP provider that reads a field of a wrapper type and lends what is inside, through the AsRef of the wrapper. It is wired as WithFieldRef.'
sidebar_label: 'UseFieldRef'
sidebar_position: 8
slug: /reference/providers/use_field_ref
---

# `UseFieldRef`

`UseFieldRef<Tag, Value>` is the [provider](/docs/reference/glossary#provider) of [Context-Generic
Programming (CGP)](/docs/) that reads the [field](./index.md) `Tag`, and lends it as a `&Value`
through `AsRef`. Use it when the field holds a wrapper around the value.

```rust
use cgp::core::field::impls::UseFieldRef;
use cgp::prelude::*;

pub struct Config {
    pub port: u16,
}

pub struct StoredConfig(pub Config);

impl AsRef<Config> for StoredConfig {
    fn as_ref(&self) -> &Config {
        &self.0
    }
}

#[cgp_fn]
pub fn port(
    &self,
    #[implicit(UseFieldRef<Symbol!("config"), Config>)] config: &Config,
) -> u16 {
    config.port
}

#[derive(HasField)]
pub struct App {
    pub config: StoredConfig,
}
```

For `&str`, `&[T]`, and `Option<&T>`, you do not need it. An [`#[implicit]`](./implicit.md) argument
and a getter make these conversions themselves.

## Forms

```rust
pub struct UseFieldRef<Tag, Value>(pub PhantomData<(Tag, Value)>);
```

- **In an `#[implicit]` argument and in [`ChainGetters`](./chain_getters.md),** write it as above.
- **In a table,** write the alias [`WithFieldRef<Tag, Value>`](../wiring/with_field_ref.md). With
  the bare name, [`cargo cgp check`](/docs/tooling/cargo-cgp/check) says that it "is not a provider
  of" the getter.
- **For a `&mut self` getter,** the field needs `AsMut<Value>` too.
- **`Value` has a size,** so it cannot be a `str` or a slice.

Source:
[`use_ref.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/use_ref.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
