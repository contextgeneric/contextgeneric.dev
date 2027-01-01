---
title: 'CanWrapError — add a detail to an error'
description: 'The CGP component that adds a detail, such as a message or a path, to an error of the context: how to call it, wire it, and write a wrapper.'
sidebar_label: 'CanWrapError'
sidebar_position: 4
slug: /reference/components/can_wrap_error
---

# `CanWrapError`

`CanWrapError<Detail>` adds a detail of the type `Detail` to an error that a context already has. It
is the component of [Context-Generic Programming (CGP)](/docs/) behind the
[wrapping](./index.md#raising-and-wrapping) of errors.

```rust
use cgp::prelude::*;

#[cgp_fn]
#[uses(ParsePort, CanWrapError<String>)]
#[use_type(HasErrorType.Error)]
pub fn parse_admin_port(&self, raw: &str) -> Result<u16, Error> {
    self.parse_port(raw)
        .map_err(|error| Self::wrap_error(error, format!("admin port {raw:?}")))
}
```

On a context with `anyhow`, the error for `"x"` prints as
`admin port "x": invalid digit found in string`. The `.wrap_error(..)` of
[`#[handle_error]`](./handle_error.md) does the same with less code, and formats the message only
when there is an error.

## Forms

```rust
#[cgp_component(ErrorWrapper)]
#[prefix(@cgp.core.error.wrapper in DefaultNamespace)]
#[derive_delegate(UseDelegate<Detail>)]
#[use_type(HasErrorType.Error)]
pub trait CanWrapError<Detail> {
    #[track_caller]
    fn wrap_error(error: Error, detail: Detail) -> Error;
}
```

The trait is in the prelude. The provider trait `ErrorWrapper` and the key `ErrorWrapperComponent`
are in `cgp::core::error`. The method has no `self`.
[`CanWrapErrorWithContext`](./can_wrap_error_with_context.md) is the component for a call that also
passes the context.

The wiring has the same forms as that of
[`CanRaiseError`](./can_raise_error.md#one-provider-for-every-source-type), with `wrapper` in the
path and the detail's type in place of the source type. `@cgp.core.error.wrapper: RaiseAnyhowError`
is one provider for every detail.

### A wrapper of your own

A provider implements `ErrorWrapper` for the details that it handles. This one adds a path to an
`anyhow::Error`:

```rust
use std::path::PathBuf;

use cgp::core::error::{
    ErrorTypeProviderComponent, ErrorWrapper, ErrorWrapperComponent,
    ErrorWrapperWithContextComponent, WrapErrorWithoutContext,
};
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

#[cgp_impl(new WrapPath)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl ErrorWrapper<PathBuf> {
    fn wrap_error(error: Error, path: PathBuf) -> Error {
        error.context(format!("in {}", path.display()))
    }
}
```

The application wires it for `PathBuf`, and keeps the `anyhow` provider for messages:

```rust
delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser: RaiseAnyhowError,
        @cgp.core.error.wrapper.ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
        @cgp.core.error.wrapper.ErrorWrapperComponent.PathBuf: WrapPath,
        @cgp.core.error.wrapper.ErrorWrapperComponent.<'a> FormattedArguments<'a>: RaiseAnyhowError,
    }
}
```

## Errors

**A call on a concrete context.** With `ErrorWrapper` in scope, `App::wrap_error(..)` fails with
`E0034`, `multiple applicable items in scope`. Write
`<App as CanWrapError<String>>::wrap_error(..)`.

Source:
[`can_wrap_error.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-error/src/traits/can_wrap_error.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
