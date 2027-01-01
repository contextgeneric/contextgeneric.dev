---
title: 'cgp-log-log: logs in the log crate'
sidebar_label: 'cgp-log-log'
sidebar_position: 2
description: 'Send the logs of generic Rust code to the log crate: the one wiring entry, a logger such as env_logger, and how to get the fields of a line printed.'
---

# `cgp-log-log`

`cgp-log-log` sends the logs of an application that uses [Context-Generic Programming (CGP)](/docs/)
to the `log` crate. This [logging backend](./index.md) suits a program that already has a logger for
`log`, such as `env_logger`.

```bash
cargo add cgp cgp-log-log
cargo add env_logger --features kv
```

One entry in the [wiring](/docs/reference/glossary#wiring) connects it to every function that logs:

```rust
use cgp::prelude::*;
use cgp_log_log::LogToLogComponents;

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

        @cgp.core.log: LogToLogComponents,
    }
}
```

The program installs its logger as usual. This one leaves the time out:

```rust
fn main() {
    env_logger::builder().format_timestamp(None).init();

    App.serve(8080);
}
```

In a program named `server`, `RUST_LOG=debug cargo run` prints:

```text
[DEBUG server] opening the socket
[INFO  server] listening port=8080
```

## Fields

The fields of a line reach the logger as the key-values of its record. Not every logger prints them.
`env_logger` does so with its feature `kv`, which the command above turns on. Without it, the second
line ends after `listening`.

## Filtering

A line first has to be within the maximum level of `log`. The logger then accepts or refuses it by
its level and its target. `env_logger` sets both from `RUST_LOG`. A line that is refused does not
compute its fields or its message.

Without an installed logger, `log` drops every line.

## The providers

| Name | What it does |
| --- | --- |
| `LogToLogComponents<Fields>` | Serves everything below `@cgp.core.log`. `Fields` adds fields to each line, and can be left out |
| `LogToLog` | Is the filter and the logger alone. As `LogToLog<true>`, the logger [checks each line again](./index.md#deciding-one-part-yourself) |
| `AsLogLevel` | Gives the `log` level of a level type, also for a level type of your own |

Source:
[`cgp-log-log`](https://github.com/contextgeneric/cgp-crates/tree/main/crates/log/cgp-log-log)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
