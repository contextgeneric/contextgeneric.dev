---
title: 'cgp-log-slog: logs in a slog logger'
sidebar_label: 'cgp-log-slog'
sidebar_position: 3
description: 'Send the logs of generic Rust code to a slog logger that the application holds in a field: the wiring, the global logger, and the levels of a build.'
---

# `cgp-log-slog`

`cgp-log-slog` sends the logs of an application that uses [Context-Generic Programming
(CGP)](/docs/) to a `slog` logger. A `slog` program passes its loggers around as values, so with
this [logging backend](./index.md) the application holds one in a field.

```bash
cargo add cgp cgp-log-slog slog slog-term
```

The [wiring](/docs/reference/glossary#wiring) has the entry for the backend, and a second one that
names the field:

```rust
use cgp::core::field::impls::UseField;
use cgp::prelude::*;
use cgp_log_slog::{LogToSlogComponents, SlogLoggerGetterComponent};
use slog::{Drain, Logger, o};

#[cgp_fn]
#[handle_log]
pub fn serve(&self, port: u16) {
    log_debug!("opening the socket");
    log_info!(port = port; "listening");
}

#[derive(HasField)]
pub struct App {
    pub slog_logger: Logger,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log: LogToSlogComponents,
        @cgp.log.slog.SlogLoggerGetterComponent: UseField<Symbol!("slog_logger")>,
    }
}
```

The application is created with its logger. This one prints through `slog-term`, and adds the name
of the server to each line:

```rust
fn root_logger() -> Logger {
    let decorator = slog_term::PlainSyncDecorator::new(std::io::stderr());
    let drain = slog_term::FullFormat::new(decorator).build().fuse();

    Logger::root(drain, o!("server" => "a"))
}

fn main() {
    let app = App {
        slog_logger: root_logger(),
    };

    app.serve(8080);
}
```

In a debug build, this prints two lines, each after its time:

```text
DEBG opening the socket, server: a
INFO listening, port: 8080, server: a
```

## Functions without a receiver

A function without `&self` has no application to take the logger from. If such a function logs, the
context needs a global logger too, from a provider of your own:

```rust
use std::sync::LazyLock;

use cgp_log_slog::{GlobalSlogLoggerGetter, GlobalSlogLoggerGetterComponent};

static ROOT: LazyLock<Logger> = LazyLock::new(root_logger);

#[cgp_impl(new UseRootLogger)]
impl GlobalSlogLoggerGetter {
    fn global_slog_logger() -> &'static Logger {
        &ROOT
    }
}
```

Wire it below the other getter:

```rust
@cgp.log.slog.GlobalSlogLoggerGetterComponent: UseRootLogger,
```

## Filtering

The backend asks only for the maximum level that `slog` is built with. By default, this is `DEBUG`
in a debug build and `INFO` in a release build. Features of `slog`, such as `max_level_trace`,
change it.

The logger filters each line after that. A line that it drops has already computed its fields and
its message, as with the macros of `slog`. Where that takes too long, turn the level off in the
application, as [Logging backends](./index.md#deciding-one-part-yourself) describes.

## The providers

| Name | What it does |
| --- | --- |
| `LogToSlogComponents<Fields>` | Serves everything below `@cgp.core.log`. `Fields` adds fields to each line, and can be left out |
| `LogToSlog` | Is the filter and the logger alone. As `LogToSlog<true>`, the logger [checks each line again](./index.md#deciding-one-part-yourself) |
| `HasSlogLogger` | Is the getter for the logger of a context, with the key `SlogLoggerGetterComponent` |
| `HasGlobalSlogLogger` | Is the component for the global logger, with the key `GlobalSlogLoggerGetterComponent` |
| `AsSlogLevel` | Gives the `slog` level of a level type, also for a level type of your own |

Source:
[`cgp-log-slog`](https://github.com/contextgeneric/cgp-crates/tree/main/crates/log/cgp-log-slog)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
