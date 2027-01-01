---
title: 'DiscardDetail — wrap without the detail'
description: 'The CGP provider that leaves an error as it is when code wraps it, for an error type that has no place for a detail.'
sidebar_label: 'DiscardDetail'
sidebar_position: 12
slug: /reference/providers/error/discard_detail
---

# `DiscardDetail`

`DiscardDetail` is a provider of [Context-Generic Programming (CGP)](/docs/) that
[wraps](./index.md#raising-and-wrapping) an error by returning it as it is. It serves an application
whose error type has no place for a detail, or that does not want one.

```rust
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::error::DiscardDetail;
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser: RaiseAnyhowError,
        @cgp.core.error.wrapper: DiscardDetail,
    }
}
```

The `parse_port` of the [overview](./index.md#example) adds `invalid port "80a"` to its error. On
this `App`, the error prints as `invalid digit found in string` alone.

## Forms

`DiscardDetail` accepts a detail of any type, with any error type. It serves
[`CanWrapError`](./can_wrap_error.md) and
[`CanWrapErrorWithContext`](./can_wrap_error_with_context.md). Import it from `cgp::extra::error`.

The code that builds the detail still runs. Only the finished detail is dropped.

Source:
[`discard_detail.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-error-extra/src/impls/discard_detail.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
