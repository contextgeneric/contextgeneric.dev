---
title: 'SetOptional — set a field repeatedly'
description: 'Set or replace a field of a Rust struct builder whose fields are optional, and get back the value that was there before.'
sidebar_label: 'SetOptional'
sidebar_position: 3
slug: /reference/traits/optional/set_optional
---

# `SetOptional`

`set` sets a field of a builder with [optional fields](./index.md), in [Context-Generic Programming
(CGP)](/docs/). A second call replaces the value. `set_optional` also returns the earlier one:

```rust
use cgp::extra::field::impls::{HasOptionalBuilder, SetOptional};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Login {
    pub host: String,
    pub user: String,
}

pub fn has_duplicate(hosts: &[&str]) -> bool {
    let mut login = Login::optional_builder();

    for host in hosts {
        let (earlier, next) =
            login.set_optional(PhantomData::<Symbol!("host")>, (*host).to_owned());

        if earlier.is_some() {
            return true;
        }

        login = next;
    }

    false
}
```

## Forms

```rust
pub trait SetOptional<Tag> {
    type Value;

    fn set(self, _tag: PhantomData<Tag>, value: Self::Value) -> Self;

    fn set_optional(
        self,
        _tag: PhantomData<Tag>,
        value: Self::Value,
    ) -> (Option<Self::Value>, Self);
}
```

Import the trait from `cgp::extra::field::impls`. Both methods take the plain value, and return the
same type of builder.

To unset a field, call [`UpdateField`](../builder-traits/update_field.md) with a `None`:

```rust
let (_old, login) =
    UpdateField::<Symbol!("host"), IsOptional>::update_field(login, PhantomData, None);
```

## Errors

**A builder from `builder()`** does not have the method, because its fields are not optional. rustc
reports two `E0271`, of which the first expects `IsOptional`. Start with
[`optional_builder()`](./has_optional_builder.md), or call [`to_optional`](./to_optional.md).

Source:
[`set_optional.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-field-extra/src/impls/set_optional.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
