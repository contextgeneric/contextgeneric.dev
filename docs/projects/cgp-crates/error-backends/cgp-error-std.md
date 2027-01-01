---
title: 'cgp-error-std: errors as Box<dyn Error>'
sidebar_label: 'cgp-error-std'
sidebar_position: 3
description: 'Use the boxed error of the Rust standard library in generic code, without an error crate: the wiring entry, how to print the causes, and the two error types.'
---

# `cgp-error-std`

`cgp-error-std` makes the boxed error of the standard library, `Box<dyn Error + Send + Sync>`, the
error type of an application that uses [Context-Generic Programming (CGP)](/docs/). Beside `cgp`, it
depends on no other crate. This [error backend](./index.md) suits a library that should not choose
`anyhow` or `eyre` for its users.

```bash
cargo add cgp cgp-error-std
```

One entry in the [wiring](/docs/reference/glossary#wiring) connects it to every function that raises
an error:

```rust
use core::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_std::UseBoxedStdError;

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

        @cgp.core.error: UseBoxedStdError,
    }
}
```

## Printing an error

By the convention for standard errors, `{}` prints the message of the outermost error alone. Its
causes follow through `source()`:

```rust
fn main() {
    if let Err(error) = App.parse_port("80a") {
        println!("{error}");

        let mut cause = error.source();
        while let Some(error) = cause {
            println!("  caused by: {error}");
            cause = error.source();
        }
    }
}
```

```text
invalid port "80a"
  caused by: invalid digit found in string
```

An error that has a message added to it also prints the whole chain in one line, with `{:#}` or
`{:?}`:

```text
invalid port "80a": invalid digit found in string
```

An error without an added message prints in the way of its own type. By the same convention, that
leaves its causes out. Use the loop where you do not know which of the two you have.

## Getting the cause back

Adding a message puts the error into a `WrapError`. To find the original, go through `source()` as
in the loop, and call `downcast_ref` on each step. On the outermost error, `downcast_ref` finds the
`WrapError` and not the `ParseIntError`, unlike in `anyhow`.

## The providers and types

| Name | What it does |
| --- | --- |
| `UseBoxedStdError` | Serves everything below `@cgp.core.error`, with the next two providers |
| `UseBoxedStdErrorType` | Sets the error type to `Error` |
| `RaiseBoxedStdError` | Boxes standard errors, raises a message as a `StringError`, and adds a detail with a `WrapError` |
| `DisplayBoxedStdError` | Raises or wraps with the `Display` text of a value |
| `DebugBoxedStdError` | Raises or wraps with the `Debug` text of a value |
| `IntoBoxedError`, `IntoBoxedContext` | Teach `RaiseBoxedStdError` to raise or add a type of your own that is not a standard error |
| `Error` | Is the boxed error, `Box<dyn core::error::Error + Send + Sync>` |
| `StringError` | Is an error that holds only a message |
| `WrapError` | Holds a `detail`, and the error that it was added to as its `source` |

[Error backends](./index.md#another-source-type) says which source type needs which provider. The
crate declares `no_std`, and needs an allocator.

Source:
[`cgp-error-std`](https://github.com/contextgeneric/cgp-crates/tree/main/crates/error/cgp-error-std)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
