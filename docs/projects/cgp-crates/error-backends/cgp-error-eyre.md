---
title: 'cgp-error-eyre: errors with eyre and color-eyre'
sidebar_label: 'cgp-error-eyre'
sidebar_position: 2
description: 'Use eyre::Report as the error type of generic Rust code: the wiring entry, the report with its location, and how to install color-eyre in time.'
---

# `cgp-error-eyre`

`cgp-error-eyre` makes `eyre::Report` the error type of an application that uses [Context-Generic
Programming (CGP)](/docs/). It is the [error backend](./index.md) for a program that already uses
`eyre`, or that wants to change how its reports look.

```bash
cargo add cgp eyre cgp-error-eyre
```

One entry in the [wiring](/docs/reference/glossary#wiring) connects it to every function that raises
an error:

```rust
use core::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_eyre::UseEyreError;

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

        @cgp.core.error: UseEyreError,
    }
}
```

`App.parse_port("80a")` returns an ordinary `eyre::Result<u16>`.

## The report

A `main` that returns `eyre::Result<()>` prints the whole report:

```rust
fn main() -> eyre::Result<()> {
    App.parse_port("80a")?;

    Ok(())
}
```

```text
Error: invalid port "80a"

Caused by:
    invalid digit found in string

Location:
    src/main.rs:14:9
```

The location is the line in `parse_port` that raised the error, and not a line of CGP. A message
that is added later does not change it. For one line in place of the report, print the error with
`{:#}`:

```text
invalid port "80a": invalid digit found in string
```

## Using `color-eyre`

`eyre` formats each report through a handler, which an application can replace once. Install another
one, such as that of `color-eyre`, at the start of `main`:

```rust
fn main() -> eyre::Result<()> {
    color_eyre::install()?;

    App.parse_port("80a")?;

    Ok(())
}
```

It has to come before the first error. If there is no handler yet when an error is raised, `eyre`
installs its own one and keeps it. `color_eyre::install()` and `eyre::set_hook` then return an
error, so do not ignore their result.

## The providers

| Name | What it does |
| --- | --- |
| `UseEyreError` | Serves everything below `@cgp.core.error`, with the next two providers |
| `UseEyreErrorType` | Sets the error type to `eyre::Report` |
| `RaiseEyreError` | Raises standard errors and messages, and adds a detail with `wrap_err` |
| `DisplayEyreError` | Raises or wraps with the `Display` text of a value |
| `DebugEyreError` | Raises or wraps with the `Debug` text of a value |
| `IntoEyreReport`, `IntoEyreContext` | Teach `RaiseEyreError` to raise or add a type of your own that is not a standard error |
| `Error` | Is `eyre::Report`, under the name of this crate |

[Error backends](./index.md#another-source-type) says which source type needs which provider. The
crate needs `std`, because `eyre` does.

Source:
[`cgp-error-eyre`](https://github.com/contextgeneric/cgp-crates/tree/main/crates/error/cgp-error-eyre)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
