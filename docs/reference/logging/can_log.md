---
title: 'CanLog — record a line without the context'
description: 'The CGP component that records a log line from a function without a receiver, its paths in the wiring, and how to write a logger.'
sidebar_label: 'CanLog'
sidebar_position: 2
slug: /reference/components/can_log
---

# `CanLog`

`CanLog<Level, Detail>` records one line of a [log](./index.md). It is the component of
[Context-Generic Programming (CGP)](/docs/) that [`#[handle_log]`](./handle_log.md) calls in a
function without a receiver.

A provider implements its provider trait, `Logger`. This one prints each line:

```rust
use core::fmt::Debug;

use cgp::core::log::{
    EnableLog, LogFilterComponent, LogWithoutContext, Logger, LoggerComponent,
    LoggerWithContextComponent,
};
use cgp::prelude::*;

#[cgp_impl(new PrintLog)]
impl<'a, Level: Debug> Logger<Level, LogEvent<'a>> {
    fn log(level: Level, event: LogEvent<'a>) {
        println!("{level:?}: {}", event.message);
    }
}

pub struct App;

delegate_components! {
    App {
        LogFilterComponent: EnableLog,
        LoggerComponent: PrintLog,
        LoggerWithContextComponent: LogWithoutContext,
    }
}
```

[`LogWithoutContext`](./log_without_context.md) sends the lines of functions with `&self` to the
same logger.

## Forms

```rust
#[cgp_component(Logger)]
#[prefix(@cgp.core.log.logger in DefaultNamespace)]
pub trait CanLog<Level, Detail> {
    fn log(level: Level, detail: Detail);
}
```

The trait is in the prelude. The provider trait `Logger` and the key `LoggerComponent` are in
`cgp::core::log`.

- **`Level`** is one of the [level types](./log_levels.md). A provider with a generic `Level` serves
  all of them.
- **`Detail`** is what is recorded. The macros of `#[handle_log]` pass a
  [`LogEvent`](./log_event.md).

A logger may assume that the [filter](./can_filter_log.md) wanted the line. Code that calls `log`
itself therefore asks `log_enabled` first, as [this example](./log_event.md#an-event-by-hand) does.

### The wiring

[`LogToTracingComponents`](./index.md#example) wires this component with the rest of the group. To
choose a logger by itself, use one of these forms:

- **For both loggers,** in a context that joins `DefaultNamespace`:
  `@cgp.core.log.logger: RecordLog`. This entry also covers
  [`CanLogWithContext`](./can_log_with_context.md).
- **For one logger:** `@cgp.core.log.logger.LoggerComponent: PrintLog`, with a second entry for
  `LoggerWithContextComponent`.
- **For one level:** the level follows the key, as
  `@cgp.core.log.logger.LoggerComponent.LevelInfo: PrintLog`.
- **Without the namespace,** the keys stand alone, as in the example above.

Source:
[`components.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log/src/components.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
