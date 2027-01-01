---
title: 'Choosing a logging backend: tracing, log, or slog'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'Which crate sends the logs of generic Rust code to tracing, log, or slog, what one wiring entry covers, and how to read a log in a test.'
---

# Logging backends

A logging backend takes the lines that functions of [Context-Generic Programming (CGP)](/docs/) log,
and hands them to one library. Choose the crate for the library that the application has already,
and `tracing` if it has none:

| Crate | Where the lines go | What is decided before a line is computed |
| --- | --- | --- |
| [`cgp-log-tracing`](./cgp-log-tracing.md) | To the `tracing` subscriber | The level, the target, and the names of the fields, if the subscriber filters by them |
| [`cgp-log-log`](./cgp-log-log.md) | To the global logger of `log` | The maximum level, and the answer of the logger |
| [`cgp-log-slog`](./cgp-log-slog.md) | To a `slog` logger in a field of the application | The maximum level of the build |

The last column matters for a line whose fields take long to compute. If the line is refused before
that, its fields and its message are never evaluated.

## What one entry covers

A [context](/docs/reference/glossary#context) wires the whole backend in one entry. The examples on
this page use `tracing`, and the other two crates work in the same way:

```rust
use cgp::prelude::*;
use cgp_log_tracing::LogToTracingComponents;

#[cgp_fn]
#[handle_log]
pub fn serve(&self, port: u16) {
    log_debug!("opening the socket");
    log_info!(port = port; "listening");
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log: LogToTracingComponents,
    }
}
```

The entry covers every level, for functions with and without `&self`. With `slog`, the logger needs
[an entry of its own](./cgp-log-slog.md) beside it. The entry has three parts, each with a path of
its own:

| Path | Provider behind the entry |
| --- | --- |
| `@cgp.core.log.filter`, which says whether a line is wanted | `LogToTracing` |
| `@cgp.core.log.logger`, which records it | `LogToTracing` |
| `@cgp.core.log.fields`, the fields that the context adds to each line | `NoCommonLogFields`, which adds none |

To add fields, name their provider in the entry, as `LogToTracingComponents<RequestFields>`.
[`HasCommonLogFields`](/docs/reference/components/has_common_log_fields) shows how to write one.

## Deciding one part yourself

An application can turn off a level for itself, whatever the library is set to. It then wires the
three paths, and leaves the one entry out. The entry covers all that is below `@cgp.core.log`, so
the two together would conflict (`E0119`). [Levels as
types](/docs/reference/logging#levels-as-types) has such a table. Put `LogToLog` or `LogToSlog` in
the place of `LogToTracing` for another library.

The logger of a backend relies on the filter of the same backend, and does not ask the library
again. If you wire another filter in front of it, such as
[`EnableLog`](/docs/reference/providers/log/enable_log), write `<true>` behind its name:

```rust
use cgp::core::log::{EnableLog, NoCommonLogFields};
use cgp_log_tracing::LogToTracing;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.filter: EnableLog,
        @cgp.core.log.logger: LogToTracing<true>,
        @cgp.core.log.fields: NoCommonLogFields,
    }
}
```

The logger then checks each line itself. Without `<true>`, the program would record lines that the
library has turned off. [`IgnoreLog`](/docs/reference/providers/log/ignore_log) does not need this,
because it refuses every line.

## Reading the log in a test

The simplest way needs no backend. A test context has a logger that writes into one of its fields,
as [`CanLogWithContext`](/docs/reference/components/can_log_with_context) shows, and any number of
tests can do so at once.

A test can also capture what goes to `tracing`, with a subscriber for its own thread. Put such a
test alone into a file under `tests/`. `tracing` remembers for the whole process whether a line is
wanted. When another test reaches the same line first, on a thread without a subscriber, the line
can stay off for the test that captures it. This is a property of `tracing`, and its own macros lose
lines in the same way.

## Where to go next

- [Logging](/docs/reference/logging) in the reference has every macro, level, and provider.
- [Modular logging](/docs/concepts/modular-logging) explains the filter and the logger, and sends
  one function to two libraries.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
