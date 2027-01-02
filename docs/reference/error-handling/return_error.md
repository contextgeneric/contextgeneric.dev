---
title: 'ReturnError — raise the context''s own error'
description: 'The CGP provider for a source that already has the error type of the context, such as an anyhow::Error from code outside CGP.'
sidebar_label: 'ReturnError'
sidebar_position: 8
slug: /reference/providers/error/return_error
---

# `ReturnError`

`ReturnError` is a provider of [Context-Generic Programming (CGP)](/docs/) that
[raises](./index.md#raising-and-wrapping) an error which already has the error type of the context.
It returns the error as it is.

An application with `anyhow` needs it for an `anyhow::Error` that comes from ordinary code. Here,
`run_step` runs any step, and raises the error of that step:

```rust
use core::num::ParseIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp::extra::error::ReturnError;
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

#[cgp_fn]
#[handle_error(StepError)]
pub fn run_step<StepError>(
    &self,
    step: fn() -> Result<(), StepError>,
) -> Result<(), Error> {
    step().raise_error()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @cgp.core.error.raiser.ErrorRaiserComponent.anyhow::Error: ReturnError,
        @cgp.core.error.raiser.ErrorRaiserComponent.ParseIntError: RaiseAnyhowError,
    }
}
```

`App` can run a step that fails with a `ParseIntError`, and one that fails with an `anyhow::Error`.
`RaiseAnyhowError` cannot take the second, because `anyhow::Error` does not implement the standard
`Error` trait.

## Forms

`ReturnError` raises exactly one source type, the error type of the context. It serves
[`CanRaiseError`](./can_raise_error.md) and
[`CanRaiseErrorWithContext`](./can_raise_error_with_context.md). Import it from `cgp::extra::error`.

[`RaiseFrom`](./raise_from.md) accepts this source as well, since every type implements `From` for
itself. A context that already wires `RaiseFrom` for all sources does not need `ReturnError`.

Source:
[`return_error.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-error-extra/src/impls/return_error.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
