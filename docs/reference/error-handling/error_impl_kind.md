---
title: 'ErrorImplKind — is a type a standard error?'
description: 'The CGP trait that says whether a type implements the standard Error trait, so that one error provider can serve errors and messages alike.'
sidebar_label: 'ErrorImplKind'
sidebar_position: 17
slug: /reference/traits/error_impl_kind
---

# `ErrorImplKind`

`ErrorImplKind` says for a type whether it implements the standard `Error` trait. With it, one
[error provider](./index.md) of [Context-Generic Programming (CGP)](/docs/) can serve standard
errors and other types, such as messages.

Two plain impls cannot do this. Rust rejects an impl for every `E: Error` beside one for
[`FormattedArguments`](./formatted_arguments.md), because that type could implement `Error` in a
later version. The kind tells the two apart:

```rust
use core::error::Error as StdError;

use cgp::core::base::traits::ErrorImplKind;
use cgp::core::base::types::{IsImplemented, IsUnimplemented};
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
use cgp::prelude::*;

#[derive(Debug, PartialEq)]
pub struct AppError {
    pub text: String,
}

pub trait IntoAppError<Kind> {
    fn into_app_error(self) -> AppError;
}

impl<E: StdError> IntoAppError<IsImplemented> for E {
    fn into_app_error(self) -> AppError {
        AppError { text: format!("error: {self}") }
    }
}

impl IntoAppError<IsUnimplemented> for FormattedArguments<'_> {
    fn into_app_error(self) -> AppError {
        AppError { text: format!("message: {}", self.arguments) }
    }
}

#[cgp_impl(new RaiseAppError)]
#[use_type(HasErrorType.{Error = AppError})]
impl<E> ErrorRaiser<E>
where
    E: ErrorImplKind + IntoAppError<E::Kind>,
{
    fn raise_error(error: E) -> Error {
        error.into_app_error()
    }
}
```

One entry, `ErrorRaiserComponent: RaiseAppError`, now raises a `ParseIntError` and a message.
`RaiseAnyhowError` of `cgp-error-anyhow` is written in this way.

## Forms

```rust
pub trait ErrorImplKind {
    type Kind;
}
```

Import the trait from `cgp::core::base::traits`. The two kinds are empty structs in
`cgp::core::base::types`:

- **`IsImplemented`** is the kind of every type that implements `Error`, by an impl in `cgp`.
- **`IsUnimplemented`** is the kind of a type whose own crate declares it, as `cgp` does for
  `FormattedArguments`.

A type with neither has no kind, and a provider like `RaiseAppError` does not accept it. `String` is
such a type.

### A type of your own

To let the provider accept a type that is not a standard error, declare its kind and implement the
helper trait:

```rust
pub struct Rejected(pub u16);

impl ErrorImplKind for Rejected {
    type Kind = IsUnimplemented;
}

impl IntoAppError<IsUnimplemented> for Rejected {
    fn into_app_error(self) -> AppError {
        AppError { text: format!("rejected with {}", self.0) }
    }
}
```

The declaration is also a promise. If `Rejected` ever implements `Error`, its crate stops compiling
with `E0119`, ``conflicting implementations of trait `ErrorImplKind` for type `Rejected` ``.

[`DisplayImplKind`](./display_impl_kind.md) is the same trait for `Display`.

Source:
[`impl_kind.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/traits/impl_kind.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
