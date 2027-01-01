---
title: 'IgnoreLog — leave out log lines'
description: 'The CGP provider that drops log lines: as the filter of one level, or for a whole context that should not log.'
sidebar_label: 'IgnoreLog'
sidebar_position: 6
slug: /reference/providers/log/ignore_log
---

# `IgnoreLog`

`IgnoreLog` is a provider of [Context-Generic Programming (CGP)](/docs/) that drops lines of the
[log](./index.md). As the filter of a level, it keeps the calls of that level from running at all.

This application has no trace and debug lines, whatever its `tracing` subscriber asks for:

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
        @cgp.core.log.filter.LogFilterComponent.[LevelTrace, LevelDebug]: IgnoreLog,
        @cgp.core.log.filter.LogFilterComponent.[LevelInfo, LevelWarn, LevelError]: LogToTracing,
    }
}
```

The choice holds for `App` alone. The Cargo features of `log` and `tracing` that remove a level hold
for a whole build.

## Forms

Import `IgnoreLog` from `cgp::core::log`. It serves three components, for every level:

- **[`CanFilterLog`](./can_filter_log.md):** it wants no line. Neither the fields nor the message of
  a call are evaluated.
- **[`CanLog`](./can_log.md) and [`CanLogWithContext`](./can_log_with_context.md):** it records
  nothing. With another filter in front, the fields and the message of each call still run.

A context without any log names it for the whole group, as in a test:

```rust
delegate_components! {
    TestApp {
        namespace DefaultNamespace;

        @cgp.core.log: IgnoreLog,
    }
}
```

An optimized build can leave out the code of a call that the filter never wants. A build without
optimization can still contain it, with the text of the message.

## Errors

**A level without a logger.** A function that logs at a level needs a logger for it, also when the
filter drops each line. A context with a logger for each level has to name one for the dropped
levels too. Otherwise, [`cargo cgp check`](/docs/tooling/cargo-cgp/check) reports the missing entry
at the first call of such a function:

```text
error[E0599]: [CGP-E003] missing wiring for `@cgp.core.log.logger.LoggerWithContextComponent.LevelDebug.LogEvent<'_>` on `App`
```

Wire one logger for all levels, as above, or `IgnoreLog` as the logger of that level.

Source:
[`providers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log/src/providers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
