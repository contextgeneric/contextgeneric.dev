---
title: 'Life — a lifetime as a type'
description: 'What Life<''a> means in a Rust error or an expansion of CGP, and how to write it in the check of a component that has a lifetime.'
sidebar_label: 'Life'
sidebar_position: 7
slug: /reference/types/life
---

# `Life`

`Life<'a>` is a lifetime as a type. [Context-Generic Programming (CGP)](/docs/) collects the
parameters of a component in a tuple, which takes [types](./index.md) alone. You write it in one
place, in the [check](../checking/check_components.md) of a component with a lifetime:

```rust
use cgp::core::field::traits::HasField;
use cgp::core::field::types::Life;
use cgp::prelude::*;

#[cgp_component(ReferenceGetter)]
pub trait HasReference<'a, T: 'a + ?Sized> {
    fn get_reference(&self) -> &'a T;
}

pub struct Config {
    pub name: String,
}

#[cgp_impl(new GetConfig)]
#[uses(HasField<Symbol!("config"), Value = &'a Config>)]
impl<'a> ReferenceGetter<'a, Config> {
    fn get_reference(&self) -> &'a Config {
        self.get_field(PhantomData::<Symbol!("config")>)
    }
}

#[derive(HasField)]
pub struct App<'a> {
    pub config: &'a Config,
}

delegate_components! {
    <'a> App<'a> {
        ReferenceGetterComponent: GetConfig,
    }
}

check_components! {
    <'a> App<'a> {
        ReferenceGetterComponent: (Life<'a>, Config),
    }
}
```

## Forms

```rust
pub struct Life<'a>(pub PhantomData<*mut &'a ()>);
```

The type comes from `cgp::core::field::types`. In the tuple, the lifetimes stand in front of the
types, as in the trait.

- **The macros write it** into [`IsProviderFor`](../checking/is_provider_for.md), as
  `IsProviderFor<ReferenceGetterComponent, App<'a>, (Life<'a>, Config)>`. In an error, read it as
  the lifetime of the component.
- **It is exact.** A `Life<'static>` cannot stand for a shorter lifetime, as a `&'static str` can.
- **It is neither `Send` nor `Sync`.** This also holds for a provider struct with a lifetime that
  `#[cgp_impl(new ..)]` declares. It matters only if your code asks for `Provider: Send`.

## Errors

- **The plain lifetime in the tuple,** as `('a, Config)`, is read as another kind of type:

  ```text
  error: at least one trait is required for an object type
  ```

- **The type alone,** as `ReferenceGetterComponent: Config`, asks for a component with one
  parameter, and fails with `E0277`.

Source:
[`life.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/types/life.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
