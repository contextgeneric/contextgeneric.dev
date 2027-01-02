---
title: 'cgp-log-tracing: logs in tracing'
sidebar_label: 'cgp-log-tracing'
sidebar_position: 1
description: 'Send the logs of generic Rust code to tracing: the dependency, the one wiring entry, the subscriber, and how its filters see each line.'
---

# `cgp-log-tracing`

`cgp-log-tracing` sends the logs of an application that uses [Context-Generic Programming
(CGP)](/docs/) to `tracing`. It is the [logging backend](./index.md) to start with.

```bash
cargo add cgp cgp-log-tracing tracing-subscriber
```

One entry in the [wiring](/docs/reference/glossary#wiring) connects it to every function that logs:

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

Like any program with `tracing`, this one needs a subscriber, which prints the lines:

```rust
fn main() {
    tracing_subscriber::fmt().without_time().init();

    App.serve(8080);
}
```

In a program named `server`, this prints the line below. The subscriber shows lines from `INFO` on
unless it is told otherwise, so the debug line is missing:

```text
 INFO server: listening port=8080
```

## Filtering

The filters of a subscriber treat these lines as they treat those of `tracing::info!`. An
`EnvFilter`, from the feature `env-filter` of `tracing-subscriber`, can choose them by these parts:

- **Level:** `debug` shows both lines of `serve`.
- **Target:** `server=debug` does so for one module. The target is the module of the function that
  logs, unless the call sets another one.
- **Field name:** `[{port}]=info` shows only lines with a field `port`.

If the subscriber refuses a line, its fields are not computed, and its message is not formatted.

## What a line contains

Numbers, booleans, strings, and errors arrive with their types, so a subscriber that writes JSON can
keep them. Any other value arrives as text. The fields that the context adds come first.

Do not name a field `message`. `tracing` keeps the text of the line under this name. The line would
then have two fields of one name, as it would with `tracing::info!`.

`tracing` also has spans, which CGP does not open. A program can open a span itself, and the lines
that are logged inside belong to it.

## The providers

| Name | What it does |
| --- | --- |
| `LogToTracingComponents<Fields>` | Serves everything below `@cgp.core.log`. `Fields` adds fields to each line, and can be left out |
| `LogToTracing` | Is the filter and the logger alone. As `LogToTracing<true>`, the logger [checks each line again](./index.md#deciding-one-part-yourself) |
| `AsTracingLevel` | Gives the `tracing` level of a level type, also for a level type of your own |

Source:
[`cgp-log-tracing`](https://github.com/contextgeneric/cgp-crates/tree/main/crates/log/cgp-log-tracing)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
