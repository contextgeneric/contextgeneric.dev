---
title: 'Optional and default fields of a builder'
description: 'Build a Rust struct whose fields arrive while the program runs: set them in any order, then get the struct, the missing field, or defaults.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Optional fields

A struct can also be built from fields that only the running program knows, such as the lines of a
file. With these traits of [Context-Generic Programming (CGP)](/docs/), a missing field becomes an
error of the program, or gets a default.

## Example

`parse_login` reads the fields of a `Login` from text. They can come in any order, and more than
once:

```rust
use cgp::extra::field::impls::{FinalizeOptional, HasOptionalBuilder, MissingField, SetOptional};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Login {
    pub host: String,
    pub user: String,
}

pub fn parse_login(text: &str) -> Result<Login, MissingField> {
    let mut login = Login::optional_builder();

    for line in text.lines() {
        login = match line.split_once('=') {
            Some(("host", host)) => login.set(PhantomData::<Symbol!("host")>, host.to_owned()),
            Some(("user", user)) => login.set(PhantomData::<Symbol!("user")>, user.to_owned()),
            _ => login,
        };
    }

    login.finalize_optional()
}
```

For the text `host=example.org`, the result is an error that prints `missing field: user`.

## Two kinds of builder

The [builder traits](../builder-traits/index.md) keep the state of each field in the type. Each step
therefore returns another type, and a loop like the one above cannot compile.

An optional builder holds an `Option` for each field. Its type stays the same, so `set` works in a
loop, in a branch, and a second time. In return, the compiler no longer knows what is set. The end
of the build checks the fields while the program runs.

## When to use it

| The fields | Use |
| --- | --- |
| Are all set by the code | The [builder traits](../builder-traits/index.md) |
| Are set by the code, apart from some with a default | The builder traits, ended with [`finalize_with_default`](./can_finalize_with_default.md) |
| Come from another struct, and the rest are defaults | [`build_with_default`](./can_build_with_default.md) |
| May be missing, which is an error | [`optional_builder`](./has_optional_builder.md), ended with [`finalize_optional`](./finalize_optional.md) |
| May be missing, and then get a default | `optional_builder`, ended with `finalize_with_default` |
| Have to be checked against each other | A builder written by hand |

Code that knows the struct can also collect the values in variables of the type `Option`, and check
them at the end.

## Rules for the group

- **Imports:** all of these traits come from `cgp::extra::field::impls`, as does the error
  `MissingField`.
- **The struct** derives [`CgpData`](../shapes/derive_cgp_data.md), or both `HasFields` and
  `BuildField`.
- **A default is that of the field's type.** An `impl Default` for the whole struct is not used, and
  the finished struct does not show which fields got a default.
- **A field of the type `Option<T>`** has to be set like any other. `set` then takes an `Option<T>`,
  and a `None` counts as set.
- **An optional builder takes no whole struct.** Call
  [`build_from`](../casts/can_build_from.md), and the steps from
  [`#[builder]`](../builder-functions/builder.md), before [`to_optional`](./to_optional.md).

## The constructs

These traits start a build with optional fields, fill it, and end it:

| Construct | What it does |
| --- | --- |
| [`HasOptionalBuilder`](./has_optional_builder.md) | Starts a build in which every field is optional |
| [`ToOptional`](./to_optional.md) | Makes the fields of a started build optional |
| [`SetOptional`](./set_optional.md) | Sets or replaces a field |
| [`FinalizeOptional`](./finalize_optional.md) | Returns the struct, or the first missing field |
| [`CanFinalizeWithDefault`](./can_finalize_with_default.md) | Returns the struct, with defaults for the missing fields |
| [`CanBuildWithDefault`](./can_build_with_default.md) | Does a whole build from another struct and defaults |

Two types say how a field changes its state. You name them only to write such an operation yourself:

| Construct | What it does |
| --- | --- |
| [`TransformMapDefault`](./transform_map_default.md) | Fills each missing field with its default |
| [`TransformOptional`](./transform_optional.md) | Wraps each field in an `Option` |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
