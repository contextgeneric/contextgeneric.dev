---
title: 'Log without choosing the logging library'
sidebar_label: 'Modular logging'
sidebar_position: 2
slug: /concepts/modular-logging
description: 'How a Rust function logs without naming tracing or log, and how each application picks the library, the levels that run, and the fields on every line.'
---

# Modular logging

A function that calls `tracing::info!` depends on `tracing`, and so does every program that uses the
function. In [Context-Generic Programming (CGP)](/docs/), a function can log without naming a
library:

```rust
use core::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
#[handle_log]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    log_debug!("parsing {raw:?}");

    let port = raw
        .parse::<u16>()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")?;

    log_info!(port = port; "parsed the port");
    Ok(port)
}
```

The attribute [`#[handle_log]`](/docs/reference/attributes/handle_log) provides the macros, which
read like those of `tracing`. In the same way, [`#[handle_error]`](./modular-error-handling.md)
leaves the error type open.

An application names its library once, in its [wiring](/docs/reference/glossary#wiring). This one
logs to `tracing`:

```rust
use cgp_error_anyhow::UseAnyhowError;
use cgp_log_tracing::LogToTracingComponents;

pub struct Server;

delegate_components! {
    Server {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log: LogToTracingComponents,
    }
}
```

As in any program with `tracing`, `main` sets up a subscriber. With one that shows debug lines, a
call of `Server.parse_port("8080")` prints:

```text
DEBUG ports: parsing "8080"
 INFO ports: parsed the port port=8080
```

`ports` is the name of the program.

## Another library for the same function

A command-line tool can use the same function and log to the `log` crate. Only its entry for logs
differs:

```rust
use cgp_log_log::LogToLogComponents;

pub struct Cli;

delegate_components! {
    Cli {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log: LogToLogComponents,
    }
}
```

`Cli.parse_port("8080")` reaches the logger of the `log` crate. `env_logger`, with its feature `kv`,
prints the two lines in its own form:

```text
[DEBUG ports] parsing "8080"
[INFO  ports] parsed the port port=8080
```

Both libraries already let an application decide where its lines go, by a subscriber or a logger.
The code that logs still has to name one of the libraries, though, and usually the whole program
shares the choice. Here `parse_port` names neither, and each
[context](/docs/reference/glossary#context) makes a choice of its own. `Server` and `Cli` could even
be in one program.

## How a log call works

The context has two parts for its logs. The **filter** says whether a line is wanted, and the
**logger** records it. `#[handle_log]` turns `log_info!` into a call of the filter and, if the line
is wanted, a call of the logger.

The fields and the message are computed between the two calls. In a context whose filter refuses
debug lines, the `{raw:?}` of the first call is never formatted. A field that takes long to compute
therefore costs nothing while its level is off.

Both parts are requirements of the function. They stay out of its trait, so the signature of
`parse_port` does not show that it logs, as [Impl-side
dependencies](../core-ideas/impl-side-dependencies.md) explains. The entry `LogToTracingComponents`
provides both parts for every level.

## The level as a type

Each macro passes its level as a type, such as `LevelDebug` for `log_debug!`. The wiring chooses
providers by type, so a context can decide about each level separately. This one turns the two
lowest off:

```rust
use cgp::core::log::{
    IgnoreLog, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn, LogFilterComponent,
    NoCommonLogFields,
};
use cgp_log_tracing::LogToTracing;

pub struct QuietServer;

delegate_components! {
    QuietServer {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log.logger: LogToTracing,
        @cgp.core.log.fields: NoCommonLogFields,
        @cgp.core.log.filter.LogFilterComponent.[LevelTrace, LevelDebug]: IgnoreLog,
        @cgp.core.log.filter.LogFilterComponent.[LevelInfo, LevelWarn, LevelError]: LogToTracing,
    }
}
```

`QuietServer.parse_port("8080")` records only the line at `INFO`, also with a subscriber that shows
debug lines. The Cargo features of `tracing` and `log` can turn a level off as well, but they do so
for the whole build. Here, `Server` in the same program still logs at every level.

A level can also be a value, such as one from a configuration file. The macro `log_any_level!` takes
it, and the filter then decides while the program runs. All such calls have the level type
`AnyLogLevel`, which a context wires beside the other five.

## Fields that the context adds

A line often needs a value that the function does not know, such as the ID of the request that it
works for. The context can add it to each line, through a provider of
[`HasCommonLogFields`](/docs/reference/components/has_common_log_fields):

```rust
use cgp::core::log::{CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogValue};

#[cgp_impl(new RequestIdFields)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &["request_id"];

    fn with_common_log_values<R>(
        &self,
        #[implicit] request_id: &u64,
        f: impl FnOnce(&[&dyn LogValue]) -> R,
    ) -> R {
        f(&[request_id])
    }
}

#[derive(HasField)]
pub struct Request {
    pub request_id: u64,
}

delegate_components! {
    Request {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log: LogToTracingComponents<RequestIdFields>,
    }
}
```

`Request` is a context for a single request. `Request { request_id: 7 }.parse_port("8080")` prints
the ID on both lines, and `parse_port` is still the same function:

```text
DEBUG ports: parsing "8080" request_id=7
 INFO ports: parsed the port request_id=7 port=8080
```

Only a function with `&self` gets these fields, because any other has no context to read them from.

## A log that a test reads

Tests often share one global logger, and then see the lines of each other. A test context can have a
logger of its own instead, which writes into a field:

```rust
use core::cell::RefCell;
use core::fmt::Debug;

use cgp::core::log::{EnableLog, LoggerWithContext, LoggerWithContextComponent};

#[cgp_impl(new RecordLog)]
impl<'a, Level: Debug> LoggerWithContext<Level, LogEvent<'a>> {
    fn log_with_context(
        &self,
        #[implicit] log_lines: &RefCell<Vec<String>>,
        level: Level,
        event: LogEvent<'a>,
    ) {
        log_lines.borrow_mut().push(format!("{level:?} {}", event.message));
    }
}

#[derive(HasField, Default)]
pub struct TestApp {
    pub log_lines: RefCell<Vec<String>>,
}

delegate_components! {
    TestApp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.log.logger: RecordLog,
        @cgp.core.log.filter: EnableLog,
    }
}
```

After `app.parse_port("8080")`, the field `log_lines` holds `LevelDebug parsing "8080"` and
`LevelInfo parsed the port`.

## The limits of the abstraction

- **It covers single lines, and not spans.** An application with `tracing` can open a span around a
  call itself, and the lines inside then belong to that span.
- **A level that is off still needs a logger.** `parse_port` contains a debug line, so its context
  has to have a logger for that level. Turn a level off in the filter, as `QuietServer` does.
- **An entry for all of `@cgp.core.log` conflicts with one below it** (`E0119`). To decide one part
  separately, wire the logger, the filter, and the fields one by one.

## Where to go next

- [Logging](/docs/reference/logging) in the reference says what to wire for each purpose, and has a
  page for each construct.
- [Handle Errors and Log](/docs/tutorials/errors-and-logging) is a tutorial that builds a program
  with `anyhow` and `tracing`.
- [cgp-crates](/docs/projects/cgp-crates) has the crates for `tracing`, `log`, and `slog`, and says
  which of them to choose.
- [Modular error handling](./modular-error-handling.md) explains the same idea for errors.
- [Impl-side dependencies](../core-ideas/impl-side-dependencies.md) explains how a function can need
  something that its trait does not show.
- *In practice:* [`payment-import`](/docs/projects/cgp-examples/payment-import) logs to `tracing` in
  its nightly application, and into a list in its tests.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
