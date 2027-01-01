---
title: 'Logging with tracing or a logger of your own'
description: 'Log from CGP functions with log_info! and similar macros, and send the lines to tracing with one wiring entry: the constructs for logging, with one program.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Logging

A function written with [Context-Generic Programming (CGP)](/docs/) logs with macros such as
`log_info!`, and the application decides where the lines go. The constructs on this page write the
lines, connect them to a library such as `tracing`, and add fields that the application knows.

## Example

`serve` logs two lines, and the application sends them to `tracing`:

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

The last entry chooses `tracing` for all logs of `App`. It comes from the crate
[`cgp-log-tracing`](/docs/projects/cgp-crates/logging-backends/cgp-log-tracing), which an
application adds beside `cgp`. The tutorial [Handle Errors and
Log](/docs/tutorials/errors-and-logging) sets it up step by step. Like any program with `tracing`,
this one also needs a subscriber, here from `tracing-subscriber`:

```rust
pub fn main() {
    tracing_subscriber::fmt().init();

    App.serve(8080);
}
```

In a program named `server`, this prints the time and then the line below. The subscriber leaves out
the debug line, because it shows lines from `INFO` on unless it is told otherwise:

```text
 INFO server: listening port=8080
```

## The filter and the logger

The [context](/docs/reference/glossary#context) has two parts for its logs. A call of `log_info!`
first asks the *filter*, which says whether the line is wanted. After a yes, the call computes its
fields and its message, and hands them to the *logger*, which records them. For a line that is off,
only the filter runs.

`log_info!` is a [magic method](/docs/reference/glossary#magic-method) in the form of a macro:
[`#[handle_log]`](./handle_log.md) turns it into these two steps before the compiler sees it. The
entry `LogToTracingComponents` names `tracing` for both of them. [Modular
logging](/docs/concepts/modular-logging) explains why the two are separate, and sends one function
to two libraries.

## Levels as types

The level of a call is a type, such as `LevelDebug` for `log_debug!`. Wiring chooses by type, so an
application can treat each level differently. This one drops the two lowest, whatever the subscriber
says:

```rust
use cgp::core::log::{
    IgnoreLog, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn, LogFilterComponent,
    NoCommonLogFields,
};
use cgp_log_tracing::LogToTracing;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.logger: LogToTracing,
        @cgp.core.log.fields: NoCommonLogFields,
        @cgp.core.log.filter.LogFilterComponent.[LevelTrace, LevelDebug]: IgnoreLog,
        @cgp.core.log.filter.LogFilterComponent.[LevelInfo, LevelWarn, LevelError]: LogToTracing,
    }
}
```

The three paths below `@cgp.core.log` are the logger, the filter, and the fields that the context
adds to each line. `LogToTracingComponents` wires all three, and here they are wired one by one.

## Fields from the context

Often each line should have a value that the logging function does not know, such as the ID of a
request. The context adds it to every line through
[`HasCommonLogFields`](./has_common_log_fields.md). With a context for one request, the same `serve`
then logs this:

```text
 INFO server: listening request_id=7 user="ada" port=8080
```

## When to use it

Put [`#[handle_log]`](./handle_log.md) on each function or provider that logs. A function that only
one program uses can call `tracing::info!` directly, and needs nothing from this group.

In the wiring, choose by what should happen with the lines:

| You want | What to wire |
| --- | --- |
| Lines in `tracing` | `LogToTracingComponents`, as in the example. [The crates for `log` and `slog`](/docs/projects/cgp-crates/logging-backends) work in the same way |
| The same value on each line | A provider of [`HasCommonLogFields`](./has_common_log_fields.md), as `LogToTracingComponents<RequestFields>` |
| No lines of one level | [`IgnoreLog`](./ignore_log.md) as the filter of that level |
| No lines at all | `@cgp.core.log: IgnoreLog` |
| Lines that a test reads | [A logger of your own](./can_log_with_context.md), with [`EnableLog`](./enable_log.md) as the filter |

## Rules for the group

- **Imports:** the attribute, the four traits below, `LogEvent`, and `AnyLogLevel` are in the
  prelude. Everything else is in `cgp::core::log`. The macros such as `log_info!` need no import,
  and exist only under the attribute.
- **Each level needs a filter and a logger,** also a level that is off. `LogToTracingComponents` has
  both for every level.
- **One entry for everything, or one for each part:** the entry `@cgp.core.log` covers every path
  that starts with it. A second entry below it fails with `E0119`, so an application that decides
  one part by itself wires the three paths, as above.
- **Calls with and without the context:** in a function with `&self`, the logger gets the context,
  and can add its fields. A function without a receiver logs too, without these fields.
- **Events, and not spans:** the group records single lines. A program with `tracing` can open a
  span around a call itself, and the lines inside belong to that span.

## The constructs

These are for the functions and providers that log:

| Construct | What it does |
| --- | --- |
| [`#[handle_log]`](./handle_log.md) | Gives a function or provider the macros `log_trace!` to `log_error!` and `log_any_level!` |
| [`LogValue`](./log_value.md) | Makes a type usable as the value of a field |
| [`AnyLogLevel` and the level types](./log_levels.md) | Name the level of a line, as a value or as a type |

These four are what the wiring of a context serves, with the type that they pass on:

| Construct | What it does |
| --- | --- |
| [`CanFilterLog`](./can_filter_log.md) | Says whether a line is wanted |
| [`CanLogWithContext`](./can_log_with_context.md) | Records a line, and lets the provider read the context |
| [`CanLog`](./can_log.md) | Records a line from a function without a receiver |
| [`HasCommonLogFields`](./has_common_log_fields.md) | Gives the fields that the context adds to each line |
| [`LogEvent`](./log_event.md) | Holds the place, the message, and the fields of a line that is passed to the logger |

These providers serve the traits without a library:

| Provider | What it does |
| --- | --- |
| [`IgnoreLog`](./ignore_log.md) | Drops lines, as a filter or as a logger |
| [`EnableLog`](./enable_log.md) | Is a filter that wants every line |
| [`NoCommonLogFields`](./no_common_log_fields.md) | Adds no fields |
| [`LogWithoutContext`](./log_without_context.md) | Passes a line logged with the context on to the plain logger |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
