---
title: 'AnyLogLevel and the log level types'
description: 'The level types of CGP logging, LevelTrace to LevelError, which wiring can tell apart, and AnyLogLevel for a level chosen at runtime.'
sidebar_label: 'Log levels'
sidebar_position: 12
slug: /reference/types/log_levels
---

# Log levels

The level of a line in a [log](./index.md) is a type in [Context-Generic Programming
(CGP)](/docs/): `LevelTrace`, `LevelDebug`, `LevelInfo`, `LevelWarn`, or `LevelError`. Wiring can
therefore choose a provider for each level. `AnyLogLevel` is the type for a level that is only known
while the program runs.

This application drops the two lowest levels:

```rust
use cgp::core::log::{
    IgnoreLog, LevelDebug, LevelError, LevelInfo, LevelTrace, LevelWarn, LogFilterComponent,
    NoCommonLogFields,
};
use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.logger: LogToTracing,
        @cgp.core.log.fields: NoCommonLogFields,
        @cgp.core.log.filter.LogFilterComponent.[
            LevelTrace,
            LevelDebug,
        ]: IgnoreLog,
        @cgp.core.log.filter.LogFilterComponent.[
            LevelInfo,
            LevelWarn,
            LevelError,
            AnyLogLevel,
        ]: LogToTracing,
    }
}
```

## Forms

```rust
pub struct LevelTrace;

pub enum AnyLogLevel {
    Trace,
    Debug,
    Info,
    Warn,
    Error,
}
```

- **The five level types** are empty structs in `cgp::core::log`. The macros of
  [`#[handle_log]`](./handle_log.md) name them, as `log_info!` names `LevelInfo`.
- **`AnyLogLevel`** is in the prelude, and `log_any_level!` takes a value of it. In the wiring, it
  is a sixth level. An application with a filter for each level needs an entry for it when one of
  its functions [chooses a level at runtime](./handle_log.md#a-level-chosen-at-runtime).
- **Each level type converts** into the `AnyLogLevel` of its name, as
  `AnyLogLevel::from(LevelWarn)`.
- **The order** goes from `Trace` up to `Error`, so `AnyLogLevel::Trace < AnyLogLevel::Error`. The
  levels of `log` and `tracing` are ordered the other way.

Source:
[`levels.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log/src/levels.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
