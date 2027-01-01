---
title: 'RaiseInfallible — for a step that cannot fail'
description: 'The CGP provider for core::convert::Infallible, which generic code meets when the step it runs cannot fail.'
sidebar_label: 'RaiseInfallible'
sidebar_position: 9
slug: /reference/providers/error/raise_infallible
---

# `RaiseInfallible`

`RaiseInfallible` is a provider of [Context-Generic Programming (CGP)](/docs/) that
[raises](./index.md#raising-and-wrapping) `core::convert::Infallible`, the error type of a step that
cannot fail. Generic code needs such an entry, although it never runs.

`to_port` converts any number to a port. The conversion from a `u32` can fail with a
`TryFromIntError`. The one from a `u8` cannot, and its error type is `Infallible`:

```rust
use core::convert::Infallible;
use core::num::TryFromIntError;

use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, RaiseErrorWithoutContext,
    error_type_provider,
};
use cgp::extra::error::{RaiseFrom, RaiseInfallible};
use cgp::prelude::*;

#[cgp_fn]
#[handle_error(Number::Error)]
pub fn to_port<Number: TryInto<u16>>(&self, number: Number) -> Result<u16, Error> {
    number.try_into().raise_error()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;
        type @cgp.core.error.error_type_provider::Error = AppError;

        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @cgp.core.error.raiser.ErrorRaiserComponent.TryFromIntError: RaiseFrom,
        @cgp.core.error.raiser.ErrorRaiserComponent.Infallible: RaiseInfallible,
    }
}
```

`AppError` is an enum with a `From<TryFromIntError>` impl. With both entries, `App.to_port(80u8)`
and `App.to_port(70_000u32)` compile.

## Forms

`RaiseInfallible` raises only `Infallible`, into any error type. It serves
[`CanRaiseError`](./can_raise_error.md) and
[`CanRaiseErrorWithContext`](./can_raise_error_with_context.md). Import it from `cgp::extra::error`.

An application with [`UseAnyhowError`](./index.md#example) does not need it. `Infallible` implements
the standard `Error` trait, so the `anyhow` provider covers it.

Source:
[`infallible.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-error-extra/src/impls/infallible.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
