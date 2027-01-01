---
title: 'HasCommonLogFields — fields for every line'
description: 'The CGP component that adds the fields of a context, such as a request ID, to each log line, with a provider and its output in tracing.'
sidebar_label: 'HasCommonLogFields'
sidebar_position: 5
slug: /reference/components/has_common_log_fields
---

# `HasCommonLogFields`

`HasCommonLogFields` gives the fields that a context adds to each line of its [log](./index.md),
such as the ID of a request. It is a component of [Context-Generic Programming (CGP)](/docs/), and
the functions that log do not know about these fields.

```rust
use cgp::core::log::{CommonLogFieldsGetter, CommonLogFieldsGetterComponent, LogValue};
use cgp::prelude::*;
use cgp_log_tracing::LogToTracingComponents;

#[cgp_impl(new RequestFields)]
impl CommonLogFieldsGetter {
    const COMMON_LOG_KEYS: &'static [&'static str] = &["request_id", "user"];

    fn with_common_log_values<R>(
        &self,
        #[implicit] request_id: u64,
        #[implicit] user: &str,
        f: impl FnOnce(&[&dyn LogValue]) -> R,
    ) -> R {
        f(&[&request_id, &user])
    }
}

#[derive(HasField)]
pub struct Request {
    pub request_id: u64,
    pub user: String,
}

delegate_components! {
    Request {
        namespace DefaultNamespace;

        @cgp.core.log: LogToTracingComponents<RequestFields>,
    }
}
```

On a `Request` with the ID 7, the `serve` of the [overview](./index.md#example) prints both fields
in front of its own:

```text
 INFO server: listening request_id=7 user="ada" port=8080
```

## Forms

```rust
#[cgp_component(CommonLogFieldsGetter)]
#[prefix(@cgp.core.log.fields in DefaultNamespace)]
pub trait HasCommonLogFields {
    const COMMON_LOG_KEYS: &'static [&'static str];

    fn with_common_log_values<R>(&self, f: impl FnOnce(&[&dyn LogValue]) -> R) -> R;
}
```

The trait is in the prelude. The provider trait `CommonLogFieldsGetter` and the key
`CommonLogFieldsGetterComponent` are in `cgp::core::log`.

- **`COMMON_LOG_KEYS`** has the names of the fields. They are a constant, because a library such as
  `tracing` has to know them before the first line.
- **`with_common_log_values`** calls `f` with one value for each key, in the same order, and returns
  what `f` returns. The values are passed to `f` and not returned, so a provider can build one
  inside the method.

Only a line from a function with a receiver gets the values, because any other call has no context
to read them from.

The loggers of the library crates need this component, also in a context without such fields.
`LogToTracingComponents` without a parameter wires [`NoCommonLogFields`](./no_common_log_fields.md)
for it. A context that wires the parts by themselves names its provider at `@cgp.core.log.fields`.

Source:
[`components.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-log-extra/src/components.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
