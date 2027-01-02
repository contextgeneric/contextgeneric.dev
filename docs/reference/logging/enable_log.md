---
title: 'EnableLog — a filter that wants every line'
description: 'The CGP log filter that lets every line through to the logger, for a logger that records all lines or decides by itself.'
sidebar_label: 'EnableLog'
sidebar_position: 7
slug: /reference/providers/log/enable_log
---

# `EnableLog`

`EnableLog` is a provider of [Context-Generic Programming (CGP)](/docs/) for
[`CanFilterLog`](./can_filter_log.md). It wants every line of the [log](./index.md), and leaves the
choice to the logger.

It suits a logger that keeps all lines, such as [that of a
test](./can_log_with_context.md), and one that decides by itself. `LogToTracing<true>` is of the
second kind, because it asks the `tracing` subscriber for each line:

```rust
use cgp::core::log::{EnableLog, NoCommonLogFields};
use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.filter: EnableLog,
        @cgp.core.log.logger: LogToTracing<true>,
        @cgp.core.log.fields: NoCommonLogFields,
    }
}
```

With this wiring, the fields and the message of a line are computed before `tracing` can refuse it.
An application that only wants `tracing` has less work with
[`LogToTracingComponents`](./index.md#example).

## Forms

`EnableLog` serves every level. Import it from `cgp::core::log`.

Do not wire it in front of the plain `LogToTracing`. That logger relies on its own filter, and would
record lines that the subscriber does not want.

Source:
[`providers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log-extra/src/providers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
