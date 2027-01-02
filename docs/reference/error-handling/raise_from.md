---
title: 'RaiseFrom — raise an error through From'
description: 'The CGP provider that raises every error for which the context''s error type has a From impl, with an application''s own error enum as the example.'
sidebar_label: 'RaiseFrom'
sidebar_position: 7
slug: /reference/providers/error/raise_from
---

# `RaiseFrom`

`RaiseFrom` is a provider of [Context-Generic Programming (CGP)](/docs/) that
[raises](./index.md#raising-and-wrapping) an error with the standard `From` trait. It suits an
application with an error type of its own.

`AppError` has one variant for a `ParseIntError`, and one for a message:

```rust
use core::num::ParseIntError;

use cgp::core::error::error_type_provider;
use cgp::extra::error::{DiscardDetail, RaiseFrom};
use cgp::prelude::*;

#[derive(Debug)]
pub enum AppError {
    Number(ParseIntError),
    Message(String),
}

impl From<ParseIntError> for AppError {
    fn from(error: ParseIntError) -> Self {
        Self::Number(error)
    }
}

impl From<FormattedArguments<'_>> for AppError {
    fn from(message: FormattedArguments<'_>) -> Self {
        Self::Message(message.arguments.to_string())
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;
        type @cgp.core.error.error_type_provider::Error = AppError;

        @cgp.core.error.raiser: RaiseFrom,
        @cgp.core.error.wrapper: DiscardDetail,
    }
}
```

The `parse_port` of the [overview](./index.md#example) now returns `AppError::Number` for `"80a"`,
and `AppError::Message` for an empty text. Its caller can match on the two. The enum has no place
for the detail of a wrapped error, so [`DiscardDetail`](./discard_detail.md) leaves the detail out.

## Forms

`RaiseFrom` raises every source type `E` for which the error type implements `From<E>`. It serves
[`CanRaiseError`](./can_raise_error.md) and
[`CanRaiseErrorWithContext`](./can_raise_error_with_context.md), and does not wrap errors. Import it
from `cgp::extra::error`.

For a source type without a `From` impl, add the impl, or give that type [another
provider](./can_raise_error.md#one-provider-for-each-source-type).

## Errors

**A missing `From` impl.** A check names the impl that the error type lacks:

```text
error[E0277]: the trait bound `AppError: From<std::io::Error>` is not satisfied
```

Source:
[`raise_from.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-error-extra/src/impls/raise_from.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
