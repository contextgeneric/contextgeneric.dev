---
title: 'DisplayError — raise errors as Display text'
description: 'The CGP provider that raises or wraps with the Display text of any value, and passes the String on to the context''s own provider for it.'
sidebar_label: 'DisplayError'
sidebar_position: 11
slug: /reference/providers/error/display_error
---

# `DisplayError`

`DisplayError` is a provider of [Context-Generic Programming (CGP)](/docs/) that [raises and
wraps](./index.md#raising-and-wrapping) with the `Display` text of a value. It formats the value
into a `String`, and passes that to the provider which the context wires for `String`.

This application uses a `String` as its error type:

```rust
use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, RaiseErrorWithoutContext,
    error_type_provider,
};
use cgp::extra::error::{DisplayError, RaiseFrom};
use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;
        type @cgp.core.error.error_type_provider::Error = String;

        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @cgp.core.error.raiser.ErrorRaiserComponent.String: RaiseFrom,
        @cgp.core.error.raiser.ErrorRaiserComponent.ParseIntError: DisplayError,
        @cgp.core.error.raiser.ErrorRaiserComponent.<'a> FormattedArguments<'a>: DisplayError,
    }
}
```

A raised `ParseIntError` becomes the text `invalid digit found in string`. The message of a
`raise_error!` becomes its own text.

## Forms

`DisplayError` accepts every type that implements `Display`, and the message of `#[handle_error]`:

- **Raising** needs an entry for `String` under `ErrorRaiserComponent`, and **wrapping** one under
  `ErrorWrapperComponent`.
- **Calls with the context** are served too, and go on to the plain component.
- **The import** is `cgp::extra::error::DisplayError`, and needs the feature `alloc` of `cgp`, which
  is off by default.
- **A type of your own without `Display`** can take part as the message does. Give it a
  [`DisplayImplKind`](./display_impl_kind.md), and implement the trait
  `IntoDisplayString<IsUnimplemented>` from `cgp::extra::error` for it.

[`DebugError`](./debug_error.md) does the same with the `Debug` text, such as
`ParseIntError { kind: InvalidDigit }`. With `anyhow`, use `DisplayAnyhowError` of
`cgp-error-anyhow`, which needs no entry for `String`.

## Errors

**The `String` entry itself.** `DisplayError` passes a `String` on to the entry for `String`. When
that entry names `DisplayError` again, the lookup never ends:

```text
error[E0275]: overflow evaluating the requirement `App: IsProviderFor<ErrorRaiserComponent, App, String>`
```

Give `String` a provider that builds the error, such as [`RaiseFrom`](./raise_from.md).

Source:
[`display_error.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-error-extra/src/impls/alloc/display_error.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
