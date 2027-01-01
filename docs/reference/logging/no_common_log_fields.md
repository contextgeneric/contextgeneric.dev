---
title: 'NoCommonLogFields — no fields from the context'
description: 'The CGP provider for a context that adds no fields of its own to its log lines, which the loggers for tracing, log, and slog ask for.'
sidebar_label: 'NoCommonLogFields'
sidebar_position: 8
slug: /reference/providers/log/no_common_log_fields
---

# `NoCommonLogFields`

`NoCommonLogFields` is a provider of [Context-Generic Programming (CGP)](/docs/) for a context that
adds no fields of its own to its [log](./index.md). It serves
[`HasCommonLogFields`](./has_common_log_fields.md) with an empty list.

The loggers of the library crates ask for the component, so a context that wires the parts one by
one has to name it:

```rust
use cgp::core::log::NoCommonLogFields;
use cgp::prelude::*;
use cgp_log_tracing::LogToTracing;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.log.[logger, filter]: LogToTracing,
        @cgp.core.log.fields: NoCommonLogFields,
    }
}
```

## Forms

Import `NoCommonLogFields` from `cgp::core::log`.
[`LogToTracingComponents`](./index.md#example) without a parameter includes it already.

## Errors

**A context without the entry.** The functions that log are then missing on the context, and the
compiler's message names the filter and the logger. [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) names the cause:

```text
error[E0599]: [CGP-E003] missing wiring for `@cgp.core.log.fields.CommonLogFieldsGetterComponent` on `App`
```

Source:
[`providers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log-extra/src/providers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
