---
title: 'FinalizeOptional — finish, or get the error'
description: 'Finish a Rust struct whose fields are optional: get the struct, or an error with the name of the first field that was never set.'
sidebar_label: 'FinalizeOptional'
sidebar_position: 4
slug: /reference/traits/optional/finalize_optional
---

# `FinalizeOptional`

`finalize_optional` ends a build with [optional fields](./index.md), in [Context-Generic Programming
(CGP)](/docs/). It returns the struct, or the first field that is missing:

```rust
use cgp::extra::field::impls::{FinalizeOptional, HasOptionalBuilder, MissingField, SetOptional};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Login {
    pub host: String,
    pub user: String,
}

pub fn login_without_user(host: String) -> Result<Login, MissingField> {
    Login::optional_builder()
        .set(PhantomData::<Symbol!("host")>, host)
        .finalize_optional()
}
```

The function always returns the error, whose `name` is `"user"`.

## Forms

```rust
pub trait FinalizeOptional: PartialData {
    fn finalize_optional(self) -> Result<Self::Target, MissingField>;
}
```

Import the trait from `cgp::extra::field::impls`.

- **It checks the fields in the order of the struct,** and stops at the first one that is missing.
- **No type needs a `Default`.** To fill the missing fields, end the build with
  [`finalize_with_default`](./can_finalize_with_default.md).

### The error

`MissingField` has the name of the field, and prints as `missing field: user`:

```rust
#[non_exhaustive]
pub struct MissingField {
    pub name: &'static str,
}
```

It implements `core::error::Error`, so `?` turns it into an `anyhow::Error`. In CGP code, [raise
it](../../error-handling/index.md) like any other error. To match it, write
`MissingField { name, .. }`. To build one, as in a test, write `MissingField::new("user")`.

## Errors

**A builder from `builder()`** does not have the method (`E0599`), since its type says already what
is set. Call [`finalize_build`](../builder-traits/finalize_build.md). One field in such a state is
enough, as after an [`UpdateField`](../builder-traits/update_field.md) to `IsNothing`.

**A tuple struct** does not have it either, because its fields have no names for the error. Use
`finalize_with_default`, or give the fields names.

Source:
[`finalize_optional.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-field-extra/src/impls/finalize_optional.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
