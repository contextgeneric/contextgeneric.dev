---
title: 'cgp-error-anyhow: errors with anyhow'
sidebar_label: 'cgp-error-anyhow'
sidebar_position: 1
description: 'Use anyhow::Error as the error type of generic Rust code: the dependency, the one wiring entry, what the errors print, and how to get the cause back.'
---

# `cgp-error-anyhow`

`cgp-error-anyhow` makes `anyhow::Error` the error type of an application that uses [Context-Generic
Programming (CGP)](/docs/). It is the [error backend](./index.md) to start with.

```bash
cargo add cgp anyhow cgp-error-anyhow
```

One entry in the [wiring](/docs/reference/glossary#wiring) connects it to every function that raises
an error:

```rust
use core::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }

    raw.parse::<u16>()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}
```

`App.parse_port("80a")` returns an ordinary `anyhow::Result<u16>`.

## Printing an error

The error keeps the message and its cause apart, as `anyhow` does with `.context(..)`. The format
decides how much is printed:

| Format | Output for `"80a"` |
| --- | --- |
| `{}` | `invalid port "80a"` |
| `{:#}` | `invalid port "80a": invalid digit found in string` |
| `{:?}` | the message, and the causes below it in a list |

A `main` that returns `anyhow::Result<()>` prints the last form.

## Getting the cause back

The `ParseIntError` is still inside, so a caller can ask for it:

```rust
fn main() {
    if let Err(error) = App.parse_port("80a") {
        if let Some(cause) = error.downcast_ref::<ParseIntError>() {
            println!("{:?}", cause.kind());
        }
    }
}
```

```text
InvalidDigit
```

This holds for errors that `RaiseAnyhowError` raises. The two providers that format an error keep
only its text.

## Without the standard library

The crate declares `no_std`, and uses `anyhow` without its feature `std`. If another crate of the
program turns this feature on, it is on here too. `anyhow` can then capture backtraces.

## The providers

| Name | What it does |
| --- | --- |
| `UseAnyhowError` | Serves everything below `@cgp.core.error`, with the next two providers |
| `UseAnyhowErrorType` | Sets the error type to `anyhow::Error` |
| `RaiseAnyhowError` | Raises standard errors and messages, and adds a detail as `anyhow` context |
| `DisplayAnyhowError` | Raises or wraps with the `Display` text of a value |
| `DebugAnyhowError` | Raises or wraps with the `Debug` text of a value |
| `IntoAnyhowError`, `IntoAnyhowContext` | Teach `RaiseAnyhowError` to raise or add a type of your own that is not a standard error |
| `Error` | Is `anyhow::Error`, under the name of this crate |

[Error backends](./index.md#another-source-type) says which source type needs which provider.

Source:
[`cgp-error-anyhow`](https://github.com/contextgeneric/cgp-crates/tree/main/crates/error/cgp-error-anyhow)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
