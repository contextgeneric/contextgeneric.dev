---
title: 'Choosing an error backend: anyhow, eyre, or std'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'Which crate to use for errors in anyhow, eyre, or a boxed standard error, which errors one wiring entry covers, and how to fix a wrong entry.'
---

# Error backends

An error backend gives a [context](/docs/reference/glossary#context) of [Context-Generic Programming
(CGP)](/docs/) its error type, and the code that turns other errors into that type. The three crates
differ in the type:

| Crate | Error type | Choose it when |
| --- | --- | --- |
| [`cgp-error-anyhow`](./cgp-error-anyhow.md) | `anyhow::Error` | the application has no error crate yet, or uses `anyhow` already |
| [`cgp-error-eyre`](./cgp-error-eyre.md) | `eyre::Report` | the application uses `eyre` already, or wants its reports, such as those of `color-eyre` |
| [`cgp-error-std`](./cgp-error-std.md) | `Box<dyn Error + Send + Sync>` | a library should not depend on an error crate |

Each of the three types can hold errors of many kinds. When the callers have to react to each kind
differently, an enum of your own suits them better. It needs none of these crates, and [Modular
error handling](/docs/concepts/modular-error-handling#an-error-type-of-your-own) shows its wiring.

## What one entry covers

The examples on this page use `anyhow`. The other two crates have the same providers under their own
names. A context wires the whole backend in one entry:

```rust
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}
```

The functions of `App` can then raise these errors:

- **Standard errors:** each type that implements the standard `Error` trait and is
  `Send + Sync + 'static`, such as `std::io::Error`. The error is kept, so `downcast_ref` finds it
  later.
- **Messages,** such as `raise_error!("no port given")`.

They can also add a message to an error, with `.wrap_error("..")`.

## Another source type

Some code fails with a type that is not a standard error. This `validate` returns a `String`:

```rust
fn validate(name: &str) -> Result<(), String> {
    if name.is_empty() {
        return Err("the name is empty".to_owned());
    }

    Ok(())
}
```

The shortest way is to raise it as a message, which needs no further wiring:

```rust
#[cgp_fn]
#[handle_error]
pub fn check_name(&self, name: &str) -> Result<(), Error> {
    validate(name).map_err(|text| raise_error!("{text}"))
}
```

If many functions raise such a type, give it a provider of its own instead. Each backend has three
providers that raise errors, and `cgp` has one for an error that is already of the right type:

| Source type | Provider |
| --- | --- |
| A standard error, or a message | `RaiseAnyhowError` |
| Text, such as `String`, or another type with `Display` | `DisplayAnyhowError` |
| A type with only `Debug` | `DebugAnyhowError`, which prints a `String` with its quotes |
| `anyhow::Error` itself, from other code | [`ReturnError`](/docs/reference/providers/error/return_error) of `cgp` |

`DisplayAnyhowError` and `DebugAnyhowError` keep the text of the error alone. The wiring then names
a provider for each source type, in place of the one entry:

```rust
use cgp::core::error::{
    ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
};
use cgp::extra::error::ReturnError;
use cgp_error_anyhow::{DisplayAnyhowError, RaiseAnyhowError, UseAnyhowErrorType};

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.wrapper: RaiseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserComponent.std::io::Error: RaiseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserComponent.<'a> FormattedArguments<'a>: RaiseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserComponent.String: DisplayAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserComponent.anyhow::Error: ReturnError,
    }
}
```

With this table, `check_name` can raise the `String` as it is:

```rust
#[cgp_fn]
#[handle_error]
pub fn check_name(&self, name: &str) -> Result<(), Error> {
    validate(name).raise_error::<String>()
}
```

Every type that the application raises now needs a line, messages included. The page of
[`CanRaiseError`](/docs/reference/components/can_raise_error) explains the paths.

## Mistakes in the wiring

Two mistakes are easy to make with a backend. The messages here come from
[`cargo cgp check`](/docs/tooling/cargo-cgp/check), which leads with the root cause for the classes
it recognizes.

**A source type that the provider does not accept.** With the one entry
`@cgp.core.error: UseAnyhowError`, a call of the last `check_name` fails:

```text
error[E0599]: [CGP-E003] `String` has no error kind: it does not implement `core::error::Error`
```

Raise a message, or wire a provider for the type, as above.

**Two backends in one context.** The type comes from one crate here, and the raiser from another:

```rust
use cgp_error_eyre::RaiseEyreError;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser: RaiseEyreError,
        @cgp.core.error.wrapper: RaiseEyreError,
    }
}
```

A call of a function that raises an error then names both types:

```text
error[E0599]: [CGP-E003] abstract type `Error` of `HasErrorType` on `App` is `cgp_error_anyhow::Error`, but `cgp_error_eyre::Error` is required
```

Take all providers from one crate.

## Borrowed details

`.wrap_error("..")` formats its message, so the message can use borrowed values. A function can also
call the trait method itself, as `Self::wrap_error(error, path)`, and then passes the value as it
is. `anyhow` and `eyre` store that value in the error, so a borrowed `&str` does not live long
enough, and the program does not compile. Write `.wrap_error("{path}")` in such a place.
`cgp-error-std` copies the text, and accepts the borrowed value too.

## Where to go next

- [Error handling](/docs/reference/error-handling) in the reference has every call, and the
  providers that need no library.
- [Modular error handling](/docs/concepts/modular-error-handling) explains why the error type, the
  raising, and the wrapping are separate choices.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the project's source. See [How AI is used in this
project](/docs/ai/disclaimer#documentation-and-reference-pages).*
