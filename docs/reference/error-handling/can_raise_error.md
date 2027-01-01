---
title: 'CanRaiseError — raise a source error'
description: 'The CGP component that turns a source error into the error type of a context: how to call it, how to wire it per source type, and how to write a raiser.'
sidebar_label: 'CanRaiseError'
sidebar_position: 3
slug: /reference/components/can_raise_error
---

# `CanRaiseError`

`CanRaiseError<SourceError>` turns an error of the type `SourceError` into the error type of a
context. It is the component of [Context-Generic Programming (CGP)](/docs/) behind the
[raising](./index.md#raising-and-wrapping) of errors.

```rust
use core::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[uses(CanRaiseError<ParseIntError>)]
#[use_type(HasErrorType.Error)]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse().map_err(Self::raise_error)
}
```

[`#[handle_error]`](./handle_error.md) writes such calls and bounds for you. Use the trait directly
where the attribute does not fit, such as under [a receiver that it does not
support](./handle_error.md#functions-without-a-receiver).

## Forms

```rust
#[cgp_component(ErrorRaiser)]
#[prefix(@cgp.core.error.raiser in DefaultNamespace)]
#[derive_delegate(UseDelegate<SourceError>)]
#[use_type(HasErrorType.Error)]
pub trait CanRaiseError<SourceError> {
    #[track_caller]
    fn raise_error(error: SourceError) -> Error;
}
```

The trait is in the prelude. The provider trait `ErrorRaiser` and the key `ErrorRaiserComponent` are
in `cgp::core::error`. The method has no `self`, because the context's type is enough to choose the
provider. [`CanRaiseErrorWithContext`](./can_raise_error_with_context.md) is the component for a
call that also passes the context.

`#[track_caller]` holds through the wiring. An error library that records where an error was raised
therefore gets the line of the call. A helper function inside a provider of your own needs the
attribute as well.

### One provider for every source type

A context in `DefaultNamespace` wires one provider for its raises at the path of the role:

```rust
@cgp.core.error.raiser: RaiseFrom,
```

This entry covers `CanRaiseErrorWithContext` too, which has the same path. A context without the
namespace names both keys, as `[ErrorRaiserComponent, ErrorRaiserWithContextComponent]: RaiseFrom`.

### One provider for each source type

The source type can follow the key in a path. This application needs the source type `String`, which
the `anyhow` provider for standard errors does not accept:

```rust
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
    RaiseErrorWithoutContext,
};
use cgp_error_anyhow::{DisplayAnyhowError, RaiseAnyhowError, UseAnyhowErrorType};

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.wrapper: RaiseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        @cgp.core.error.raiser.ErrorRaiserComponent.ParseIntError: RaiseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserComponent.String: DisplayAnyhowError,
    }
}
```

The entry with [`RaiseErrorWithoutContext`](./raise_error_without_context.md) sends the calls that
pass the context to the same two providers. A message of `raise_error!` has a type with a lifetime,
and its key is written as `ErrorRaiserComponent.<'a> FormattedArguments<'a>`.

Without the namespace,
[`open ErrorRaiserComponent;`](../wiring/delegate_components.md#choosing-a-provider-per-type-the-open-statement)
allows entries such as `@ErrorRaiserComponent.String: DisplayAnyhowError`. Older code has a
[`UseDelegate`](../wiring/use_delegate.md) table in its place.

### A raiser of your own

A provider implements `ErrorRaiser` for the source types that it handles. This one fixes the error
type to `anyhow::Error`, and words the message itself:

```rust
use anyhow::anyhow;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};

#[cgp_impl(new RaiseParseError)]
#[use_type(HasErrorType.{Error = anyhow::Error})]
impl ErrorRaiser<ParseIntError> {
    fn raise_error(error: ParseIntError) -> Error {
        anyhow!("not a number: {error}")
    }
}
```

## Errors

**A call on a concrete context.** With `ErrorRaiser` in scope, `App::raise_error(..)` fails with
`E0034`, `multiple applicable items in scope`, because the two traits have a method of this name.
Write `<App as CanRaiseError<String>>::raise_error(..)`.

Source:
[`can_raise_error.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-error/src/traits/can_raise_error.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
