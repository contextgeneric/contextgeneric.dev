---
title: 'CanRaiseErrorWithContext — raise with context'
description: 'The CGP component behind the raises of a method with &self: its provider can read the context, such as to add a session number to each error.'
sidebar_label: 'CanRaiseErrorWithContext'
sidebar_position: 5
slug: /reference/components/can_raise_error_with_context
---

# `CanRaiseErrorWithContext`

`CanRaiseErrorWithContext<SourceError>` raises an error as [`CanRaiseError`](./can_raise_error.md)
does, and also gives the provider the context. In [Context-Generic Programming (CGP)](/docs/),
[`#[handle_error]`](./handle_error.md) calls it in every [function with a receiver](./index.md).

A provider can then add what the context knows. This one puts the number of the session in front of
every error:

```rust
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
    ErrorTypeProviderComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

#[cgp_impl(new RaiseWithSession)]
#[uses(CanRaiseError<SourceError>)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl<SourceError> ErrorRaiserWithContext<SourceError> {
    fn raise_error_with_context(
        &self,
        #[implicit] session: u64,
        error: SourceError,
    ) -> Error {
        Self::raise_error(error).context(format!("session {session}"))
    }
}

#[derive(HasField)]
pub struct App {
    pub session: u64,
}

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.wrapper: RaiseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserComponent: RaiseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseWithSession,
    }
}
```

The `parse_port` of the [overview](./index.md#example) now fails on an empty text with
`session 7: no port given`, in an `App` whose session is 7. The function itself is unchanged.

## Forms

```rust
#[cgp_component(ErrorRaiserWithContext)]
#[prefix(@cgp.core.error.raiser in DefaultNamespace)]
#[derive_delegate(UseDelegate<SourceError>)]
#[use_type(HasErrorType.Error)]
pub trait CanRaiseErrorWithContext<SourceError> {
    #[track_caller]
    fn raise_error_with_context(&self, error: SourceError) -> Error;
}
```

The trait is in the prelude. The provider trait `ErrorRaiserWithContext` and the key
`ErrorRaiserWithContextComponent` are in `cgp::core::error`.

The component has the same path as `CanRaiseError`, so one entry at `@cgp.core.error.raiser` serves
both. To give it a provider of its own, name both keys below the path, as `App` does. The [forms of
the wiring](./can_raise_error.md#one-provider-for-each-source-type) are those of `CanRaiseError`.

A context whose providers do not read it wires
[`RaiseErrorWithoutContext`](./raise_error_without_context.md) here.

## Errors

**An entry for this component alone.** The ready-made providers, such as
[`RaiseFrom`](./raise_from.md), only pass a call of this component on to `CanRaiseError`. With
`ErrorRaiserWithContextComponent: RaiseFrom` and no entry for the plain key, a check fails, and
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the missing entry:

```text
error[E0277]: [CGP-E001] missing wiring for `ErrorRaiserComponent` on `App`
```

Source:
[`can_raise_error_with_context.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-error/src/traits/can_raise_error_with_context.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
