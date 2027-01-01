---
title: 'CanFilterLog — choose the wanted log lines'
description: 'The CGP component that decides whether a log line is wanted before the line is built, with a filter by target as the example.'
sidebar_label: 'CanFilterLog'
sidebar_position: 4
slug: /reference/components/can_filter_log
---

# `CanFilterLog`

`CanFilterLog<Level>` says whether a line of a [log](./index.md) is wanted. The macros of
[`#[handle_log]`](./handle_log.md) ask it before they compute anything, so only the filter runs for
a line that is off. It is a component of [Context-Generic Programming (CGP)](/docs/), and a context
wires its filter apart from its logger.

Most contexts take the filter of their library. This one keeps only the lines with the target
`server::access`:

```rust
use cgp::core::log::{LogFilter, LogFilterComponent, LogSite, NoCommonLogFields};
use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;

#[cgp_impl(new KeepAccessLog)]
impl<Level> LogFilter<Level> {
    fn log_enabled(
        _level: &Level,
        site: &'static LogSite,
        _keys: &[&'static str],
    ) -> bool {
        site.target == "server::access"
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.filter: KeepAccessLog,
        @cgp.core.log.logger: LogToTracing<true>,
        @cgp.core.log.fields: NoCommonLogFields,
    }
}
```

The logger here is `LogToTracing<true>`. With the plain `LogToTracing`, the logger relies on its own
filter, and would record a line that the subscriber does not want. The `true` makes it ask the
subscriber again.

## Forms

```rust
#[cgp_component(LogFilter)]
#[prefix(@cgp.core.log.filter in DefaultNamespace)]
pub trait CanFilterLog<Level> {
    fn log_enabled(level: &Level, site: &'static LogSite, keys: &[&'static str]) -> bool;
}
```

The trait is in the prelude. The provider trait `LogFilter` and the key `LogFilterComponent` are in
`cgp::core::log`.

- **`Level`** is one of the [level types](./log_levels.md). For `AnyLogLevel`, the filter reads the
  level from the value.
- **`site`** is the [place of the call](./log_event.md#forms), with its target, file, and line.
- **`keys`** are the names of the call's fields. Every call at one site has the same keys.

The method has no `self`, so a filter cannot read the fields of the context. It can read a setting
from a `static`, as a library such as `tracing` does.

The wiring names one filter for all levels, as `@cgp.core.log.filter: KeepAccessLog`. For a filter
of one level, the key and the level follow the path, as
`@cgp.core.log.filter.LogFilterComponent.LevelDebug: IgnoreLog`. The two forms overlap, so a context
uses one of them.

Source:
[`components.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log-extra/src/components.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
