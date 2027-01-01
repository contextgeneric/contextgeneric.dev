---
title: 'DebugError — raise errors as Debug text'
description: 'The CGP provider that raises or wraps with the Debug text of any value, and passes the String on to the context''s own provider for it.'
sidebar_label: 'DebugError'
sidebar_position: 10
slug: /reference/providers/error/debug_error
---

# `DebugError`

`DebugError` is a provider of [Context-Generic Programming (CGP)](/docs/) that
[raises and wraps](./index.md#raising-and-wrapping) with the `Debug` text of a value. It formats the
value into a `String`, and passes that to the provider which the context wires for `String`.

This application uses a `String` as its error type:

```rust
use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, RaiseErrorWithoutContext,
    error_type_provider,
};
use cgp::extra::error::{DebugError, RaiseFrom};
use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;
        type @cgp.core.error.error_type_provider::Error = String;

        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @cgp.core.error.raiser.ErrorRaiserComponent.String: RaiseFrom,
        @cgp.core.error.raiser.ErrorRaiserComponent.ParseIntError: DebugError,
        @cgp.core.error.raiser.ErrorRaiserComponent.<'a> FormattedArguments<'a>: DebugError,
    }
}
```

A raised `ParseIntError` becomes the text `ParseIntError { kind: InvalidDigit }`. The message of a
`raise_error!` becomes its own text.

## Forms

`DebugError` accepts every type that implements `Debug`:

- **Raising** needs an entry for `String` under `ErrorRaiserComponent`, and **wrapping** one under
  `ErrorWrapperComponent`.
- **Calls with the context** are served too, and go on to the plain component.
- **The import** is `cgp::extra::error::DebugError`, and needs the feature `alloc` of `cgp`, which
  is off by default.

[`DisplayError`](./display_error.md) does the same with the `Display` text, such as
`invalid digit found in string`. With `anyhow`, use `DebugAnyhowError` of `cgp-error-anyhow`, which
needs no entry for `String`.

## Errors

**The `String` entry itself.** `DebugError` passes a `String` on to the entry for `String`. When
that entry names `DebugError` again, the lookup never ends:

```text
error[E0275]: overflow evaluating the requirement `App: IsProviderFor<ErrorRaiserComponent, App, String>`
```

Give `String` a provider that builds the error, such as [`RaiseFrom`](./raise_from.md).

Source:
[`debug_error.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-error-extra/src/impls/alloc/debug_error.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
