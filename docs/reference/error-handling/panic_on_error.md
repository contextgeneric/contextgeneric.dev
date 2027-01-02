---
title: 'PanicOnError — panic in place of an error'
description: 'The CGP provider that panics with the Debug text of an error where other providers raise it, for a test that should stop at the first error.'
sidebar_label: 'PanicOnError'
sidebar_position: 13
slug: /reference/providers/error/panic_on_error
---

# `PanicOnError`

`PanicOnError` is a provider of [Context-Generic Programming (CGP)](/docs/) that panics where other
providers [raise](./index.md#raising-and-wrapping) an error. It suits a test that should stop at the
first error, at the place where it happens.

```rust
use cgp::core::error::ErrorTypeProviderComponent;
use cgp::extra::error::PanicOnError;
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

pub struct TestApp;

delegate_components! {
    TestApp {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser: PanicOnError,
        @cgp.core.error.wrapper: RaiseAnyhowError,
    }
}
```

On this context, `TestApp.parse_port("80a")` from the [overview](./index.md#example) panics with
`ParseIntError { kind: InvalidDigit }`. For an empty text, it panics with `no port given`.

## Forms

`PanicOnError` raises every source type that implements `Debug`, and the panic shows its `Debug`
text. It serves [`CanRaiseError`](./can_raise_error.md) and
[`CanRaiseErrorWithContext`](./can_raise_error_with_context.md). Import it from `cgp::extra::error`.

The context still needs an error type, because the functions name it in their return types.

Source:
[`panic_error.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-error-extra/src/impls/panic_error.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
