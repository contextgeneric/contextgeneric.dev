---
title: 'ToOptional — make all fields optional'
description: 'Make every field of an unfinished Rust struct optional, and keep those that are set, so that the rest can come in any order or be left out.'
sidebar_label: 'ToOptional'
sidebar_position: 2
slug: /reference/traits/optional/to_optional
---

# `ToOptional`

`to_optional` makes every field of an [unfinished struct](../builder-traits/index.md)
[optional](./index.md), in [Context-Generic Programming (CGP)](/docs/). A field that is set keeps
its value:

```rust
use cgp::core::field::traits::IntoBuilder;
use cgp::extra::field::impls::{FinalizeOptional, MissingField, SetOptional, ToOptional};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Login {
    pub host: String,
    pub user: String,
}

pub fn switch_user(login: Login, users: &[&str]) -> Result<Login, MissingField> {
    let mut builder = login.into_builder().to_optional();

    for user in users {
        builder = builder.set(PhantomData::<Symbol!("user")>, (*user).to_owned());
    }

    builder.finalize_optional()
}
```

The builder starts with both fields, so an empty list of users returns the same `Login`.

## Forms

```rust
pub trait ToOptional {
    type Output;

    fn to_optional(self) -> Self::Output;
}
```

Import the trait from `cgp::extra::field::impls`. A field in the state `IsPresent` becomes `Some`,
and one in the state `IsNothing` becomes `None`.

- **Call it after [`build_from`](../casts/can_build_from.md)** and after the steps of [builder
  functions](../builder-functions/index.md). An optional builder does not take them.
- **To start with no field set,** call [`optional_builder()`](./has_optional_builder.md).
- **CGP has no method for the way back.** A single field can go back to a strict state with
  [`UpdateField`](../builder-traits/update_field.md), and all fields with a
  [`TransformMap`](../maps/transform_map.md) of your own.

## Errors

**A builder that is optional already** does not have the method. The `E0599` names the type with an
`IsOptional` for each field, as in `__PartialLogin<IsOptional, IsOptional>`.

Source:
[`to_optional.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-field-extra/src/impls/to_optional.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
