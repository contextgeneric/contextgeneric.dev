---
title: 'CanWrapErrorWithContext — wrap with context'
description: 'The CGP component behind .wrap_error() in a method with &self: its provider can read the context, such as to add the user to each wrapped error.'
sidebar_label: 'CanWrapErrorWithContext'
sidebar_position: 6
slug: /reference/components/can_wrap_error_with_context
---

# `CanWrapErrorWithContext`

`CanWrapErrorWithContext<Detail>` adds a detail to an error as [`CanWrapError`](./can_wrap_error.md)
does, and also gives the provider the context. In [Context-Generic Programming (CGP)](/docs/),
[`#[handle_error]`](./handle_error.md) calls it in every [function with a receiver](./index.md).

This provider adds the user of the context to each error that is wrapped:

```rust
use cgp::core::error::{
    ErrorTypeProviderComponent, ErrorWrapperComponent, ErrorWrapperWithContext,
    ErrorWrapperWithContextComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

#[cgp_impl(new WrapWithUser)]
#[uses(CanWrapError<Detail>)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl<Detail> ErrorWrapperWithContext<Detail> {
    fn wrap_error_with_context(
        &self,
        #[implicit] user: &str,
        error: Error,
        detail: Detail,
    ) -> Error {
        Self::wrap_error(error, detail).context(format!("user {user}"))
    }
}

#[derive(HasField)]
pub struct App {
    pub user: String,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser: RaiseAnyhowError,
        @cgp.core.error.wrapper.ErrorWrapperComponent: RaiseAnyhowError,
        @cgp.core.error.wrapper.ErrorWrapperWithContextComponent: WrapWithUser,
    }
}
```

The `parse_port` of the [overview](./index.md#example) wraps the error of a text such as `"80a"`.
For the user `ada`, the error prints as follows:

```text
user ada: invalid port "80a": invalid digit found in string
```

Its message for an empty text is raised and not wrapped, so it stays `no port given`.

## Forms

```rust
#[cgp_component(ErrorWrapperWithContext)]
#[prefix(@cgp.core.error.wrapper in DefaultNamespace)]
#[derive_delegate(UseDelegate<Detail>)]
#[use_type(HasErrorType.Error)]
pub trait CanWrapErrorWithContext<Detail> {
    #[track_caller]
    fn wrap_error_with_context(&self, error: Error, detail: Detail) -> Error;
}
```

The trait is in the prelude. The provider trait `ErrorWrapperWithContext` and the key
`ErrorWrapperWithContextComponent` are in `cgp::core::error`.

One entry at `@cgp.core.error.wrapper` serves this component and `CanWrapError`. To give this one a
provider of its own, name both keys below the path, as `App` does. A context whose providers do not
read it wires [`WrapErrorWithoutContext`](./wrap_error_without_context.md) here. The ready-made
providers pass the call on to `CanWrapError`, so the plain key needs an entry as well.

Source:
[`can_wrap_error_with_context.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-error/src/traits/can_wrap_error_with_context.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
