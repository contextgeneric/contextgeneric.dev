---
title: 'Errors and logs with anyhow, tracing, and others'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'Six small Rust crates that connect generic error handling and logging to anyhow, eyre, tracing, log, or slog, with a complete program for the usual setup.'
---

# cgp-crates

`cgp-crates` is a repository of small crates that connect [Context-Generic Programming
(CGP)](/docs/) to common Rust libraries. Three of them are for errors, and three for logs. An
application takes one of each, and the common choice is `anyhow` and `tracing`:

```bash
cargo add cgp anyhow cgp-error-anyhow cgp-log-tracing tracing-subscriber
```

This program raises errors and logs, and names each library in one entry of its
[wiring](/docs/reference/glossary#wiring):

```rust
use core::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;
use cgp_log_tracing::LogToTracingComponents;

#[cgp_fn]
#[handle_error]
#[handle_log]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    let port = raw
        .parse::<u16>()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")?;

    log_info!(port = port; "parsed the port");
    Ok(port)
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log: LogToTracingComponents,
    }
}

fn main() -> anyhow::Result<()> {
    tracing_subscriber::fmt().without_time().init();

    App.parse_port("8080")?;
    App.parse_port("80a")?;

    Ok(())
}
```

In a program named `server`, the first call logs a line, and the second one fails:

```text
 INFO server: parsed the port port=8080
Error: invalid port "80a"

Caused by:
    invalid digit found in string
```

The tutorial [Handle Errors and Log](/docs/tutorials/errors-and-logging) builds such a program step
by step.

## What a backend is

Each of these crates is a **backend**: it has the code that turns the calls of CGP into calls of one
library. `cgp` itself depends on none of these libraries, so a program compiles only those that it
uses.

`parse_port` names no library either. `App` is its [context](/docs/reference/glossary#context), the
type that stands for the application, and the table of `App` chooses the backends. Another
application can call the same function with `eyre` and `log`, by two other entries.

## The crates

Each crate has a [provider](/docs/reference/glossary#provider) that an application names in one
entry:

| Library | Crate | Entry in the wiring |
| --- | --- | --- |
| `anyhow` | [`cgp-error-anyhow`](./error-backends/cgp-error-anyhow.md) | `@cgp.core.error: UseAnyhowError` |
| `eyre` | [`cgp-error-eyre`](./error-backends/cgp-error-eyre.md) | `@cgp.core.error: UseEyreError` |
| The standard library's boxed error | [`cgp-error-std`](./error-backends/cgp-error-std.md) | `@cgp.core.error: UseBoxedStdError` |
| `tracing` | [`cgp-log-tracing`](./logging-backends/cgp-log-tracing.md) | `@cgp.core.log: LogToTracingComponents` |
| `log` | [`cgp-log-log`](./logging-backends/cgp-log-log.md) | `@cgp.core.log: LogToLogComponents` |
| `slog` | [`cgp-log-slog`](./logging-backends/cgp-log-slog.md) | `@cgp.core.log: LogToSlogComponents`, and a field with the logger |

The entries need `namespace DefaultNamespace;` at the start of the table, as in the program above.
[Error backends](./error-backends/index.md) and [Logging backends](./logging-backends/index.md) say
which crate to choose, and what to wire when one entry is not enough.

The crates are in one [repository](https://github.com/contextgeneric/cgp-crates), and build on
stable Rust 1.89 or later.

## Where to go next

- [Modular error handling](/docs/concepts/modular-error-handling) and [Modular
  logging](/docs/concepts/modular-logging) explain why an application, and not the function, chooses
  the library.
- The reference on [error handling](/docs/reference/error-handling) and on
  [logging](/docs/reference/logging) has every call that a function can make.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
