---
title: 'LogWithoutContext — use the plain logger'
description: 'The CGP provider that passes log lines from methods with &self on to the plain CanLog, for a logger that does not read the context.'
sidebar_label: 'LogWithoutContext'
sidebar_position: 9
slug: /reference/providers/log/log_without_context
---

# `LogWithoutContext`

`LogWithoutContext` is a provider of [Context-Generic Programming (CGP)](/docs/) for
[`CanLogWithContext`](./can_log_with_context.md). It drops the context and calls
[`CanLog`](./can_log.md), so that one logger records [all lines](./index.md) of a context.

Wire it beside a logger of your own that does not read the context:

```rust
use core::fmt::Debug;

use cgp::core::log::{
    EnableLog, LogWithoutContext, Logger, LoggerComponent, LoggerWithContextComponent,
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
        namespace DefaultNamespace;

        @cgp.core.log.filter: EnableLog,
        @cgp.core.log.logger.LoggerComponent: PrintLog,
        @cgp.core.log.logger.LoggerWithContextComponent: LogWithoutContext,
    }
}
```

## Forms

The provider accepts every level and detail that the context's `CanLog` accepts. Import it from
`cgp::core::log`.

- **Both loggers need an entry of their own.** An entry for `@cgp.core.log.logger` covers both keys,
  so it cannot stand beside one for `LoggerWithContextComponent` (`E0119`).
- **The fields of the context are lost,** because `CanLog` has no context to read
  [them](./has_common_log_fields.md) from.
- **The loggers of the library crates do not need it.** They serve both components themselves.

Source:
[`providers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log/src/providers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
