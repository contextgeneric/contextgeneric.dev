---
title: 'Leave the error type to the application'
sidebar_label: 'Modular error handling'
sidebar_position: 1
slug: /concepts/modular-error-handling
description: 'How Rust code can fail without fixing an error type: one application uses anyhow, another its own enum, and the function that fails stays the same.'
---

# Modular error handling

A function that returns an `anyhow::Error` chooses `anyhow` for every program that calls it. With
[Context-Generic Programming (CGP)](/docs/), a function can fail and leave the error type to the
application:

```rust
use core::num::ParseIntError;

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }

    raw.parse::<u16>()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
}
```

The attribute [`#[handle_error]`](/docs/reference/attributes/handle_error) provides the calls, which
read like those of `anyhow`. `Error` is not a fixed type here. It stands for the error type of the
[context](/docs/reference/glossary#context) that the function is called on.

An application chooses that type in its [wiring](/docs/reference/glossary#wiring). This one uses
`anyhow`:

```rust
use cgp_error_anyhow::UseAnyhowError;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}
```

`App.parse_port("80a")` returns an ordinary `anyhow::Result`. Its error prints with `{:#}` as:

```text
invalid port "80a": invalid digit found in string
```

Many applications need no more than this one entry, and the tutorial [Handle Errors and
Log](/docs/tutorials/errors-and-logging) builds such a program. But `parse_port` does not name
`anyhow`, so another application can choose differently.

## An error type of your own

Some programs have to react to an error, and a text is not enough for them. This application has an
enum, so that its callers can tell a bad number from any other failure:

```rust
use cgp::core::error::error_type_provider;
use cgp::extra::error::{DiscardDetail, RaiseFrom};

#[derive(Debug)]
pub enum AppError {
    InvalidNumber(ParseIntError),
    Other(String),
}

impl From<ParseIntError> for AppError {
    fn from(error: ParseIntError) -> Self {
        Self::InvalidNumber(error)
    }
}

impl From<FormattedArguments<'_>> for AppError {
    fn from(message: FormattedArguments<'_>) -> Self {
        Self::Other(message.arguments.to_string())
    }
}

pub struct StrictApp;

delegate_components! {
    StrictApp {
        namespace DefaultNamespace;
        type @cgp.core.error.error_type_provider::Error = AppError;

        @cgp.core.error.raiser: RaiseFrom,
        @cgp.core.error.wrapper: DiscardDetail,
    }
}
```

`StrictApp.parse_port("80a")` returns `AppError::InvalidNumber`, with the `ParseIntError` inside.
For an empty text, it returns `AppError::Other`. `parse_port` is still the same function.

The table of `StrictApp` shows that `UseAnyhowError` in fact makes three choices at once:

- **The error type,** here `AppError`.
- **Raising:** how an error of another type becomes the error of the application. `RaiseFrom` uses
  the `From` impls of the enum.
- **Wrapping:** what happens to a message that is added to an error. The enum has no place for one,
  so `DiscardDetail` drops it.

## What the function asks for

`#[handle_error]` turns the calls in `parse_port`, such as `raise_error!`, into ordinary trait
methods. A smaller function shows this. It raises one kind of error:

```rust
#[cgp_fn]
#[handle_error]
pub fn parse_retries(raw: &str) -> Result<u8, Error> {
    raw.parse::<u8>().raise_error::<ParseIntError>()
}
```

Without the attribute, you would write it in this way:

```rust
#[cgp_fn]
#[uses(CanRaiseError<ParseIntError>)]
#[use_type(HasErrorType.Error)]
pub fn parse_retries(raw: &str) -> Result<u8, Error> {
    raw.parse::<u8>().map_err(Self::raise_error)
}
```

`HasErrorType` is the trait with the error type, and
[`CanRaiseError<ParseIntError>`](/docs/reference/components/can_raise_error) the one that turns a
`ParseIntError` into it. Wrapping has a trait as well,
[`CanWrapError`](/docs/reference/components/can_wrap_error). Each source type has a bound of its
own, so the compiler checks that the application can handle every error that the function raises.

These bounds stay on the implementation, as [Impl-side
dependencies](../core-ideas/impl-side-dependencies.md) explains. Code that calls `parse_port` asks
for the trait `ParsePort` alone. It does not repeat the kinds of errors inside.

## Errors that pass through

All functions that are called on one context have the same `Error`. An error can therefore go from
one to the next with `?`, and each can add what it knows:

```rust
#[cgp_fn]
#[uses(ParsePort)]
#[handle_error]
pub fn parse_address(&self, path: &str, host: &str, port: &str) -> Result<String, Error> {
    let port = self.parse_port(port).wrap_error("in {path}")?;

    Ok(format!("{host}:{port}"))
}
```

On `App`, the message then starts with the name of the file:

```text
in server.conf: invalid port "80a": invalid digit found in string
```

If each function had an error type of its own, every step between them would need a conversion.

## Details that the context knows

Sometimes each error should have a value that the failing function does not know, such as the batch
that a nightly job works on. In a function with `&self`, raising also passes the context to the
provider. A provider of the application can read a field there, and add it to the message:

```rust
use cgp::core::error::{
    ErrorRaiser, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
    ErrorTypeProviderComponent,
};
use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

#[cgp_impl(new WithBatch<Inner>)]
#[use_type(HasErrorType.Error)]
impl<'a, Inner> ErrorRaiserWithContext<FormattedArguments<'a>>
where
    Inner: for<'b> ErrorRaiser<Self, FormattedArguments<'b>>,
{
    fn raise_error_with_context(
        &self,
        #[implicit] batch: &str,
        message: FormattedArguments<'a>,
    ) -> Error {
        Inner::raise_error(FormattedArguments::new(format_args!(
            "{} (batch {batch})",
            message.arguments
        )))
    }
}

#[derive(HasField)]
pub struct NightlyImport {
    pub batch: String,
}

delegate_components! {
    NightlyImport {
        namespace DefaultNamespace;

        @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
        @cgp.core.error.raiser.ErrorRaiserWithContextComponent: WithBatch<RaiseAnyhowError>,
        @cgp.core.error.wrapper: RaiseAnyhowError,
    }
}

#[cgp_fn]
#[handle_error]
pub fn check_amount(&self, amount: u64, limit: u64) -> Result<(), Error> {
    if amount > limit {
        return Err(raise_error!("{amount} is above the limit of {limit}"));
    }

    Ok(())
}
```

In the batch `b7`, `import.check_amount(11, 10)` fails with this message:

```text
11 is above the limit of 10 (batch b7)
```

`WithBatch` handles messages. An application that also raises other types adds an entry for each of
them, as the page of
[`CanRaiseErrorWithContext`](/docs/reference/components/can_raise_error_with_context) describes.

## An error vocabulary of your own

Raising chooses by the type of the source. This does not help where one type stands for several
problems. In a web service, "you must log in first" and "no such page" are both text, and need
different status codes. The application can define a component that takes the status as well:

```rust
#[cgp_component(HttpErrorRaiser)]
#[use_type(HasErrorType.Error)]
pub trait CanRaiseHttpError<Status, Detail> {
    fn raise_http_error(status: Status, detail: Detail) -> Error;
}
```

A handler calls `Self::raise_http_error(Unauthorized, "you must log in first")`. `Unauthorized` is
an empty struct, and the wiring decides which number and which error type it leads to. CGP's own
traits for errors are components of the same kind.

## The limits of the choice

- **A context has one error type.** A program with two kinds of errors gives them different
  contexts, or one enum that has both.
- **The parts of the choice have to agree.** With `AppError`, each source type needs a `From` impl.
  A new error type often needs another way to raise as well.
- **Text loses the original error.** A provider such as
  [`DisplayError`](/docs/reference/providers/error/display_error) turns an error into a message, and
  no caller can get the `ParseIntError` back. Keep the error, as `anyhow` and `AppError` do, where
  somebody has to react to it.

## Where to go next

- [Error handling](/docs/reference/error-handling) in the reference says what to wire for each error
  type, and has a page for each construct.
- [cgp-crates](/docs/projects/cgp-crates) has the crates for `anyhow`, `eyre`, and the boxed error
  of the standard library, and says which of them to choose.
- [Modular logging](./modular-logging.md) uses the same design for log lines.
- [Abstract types](../core-ideas/abstract-types.md) explains how a name like `Error` can stand for a
  type that the application chooses.
- *In practice:* [`payment-import`](/docs/projects/cgp-examples/payment-import) uses `WithBatch` in a
  whole program, and adds the batch to its log too.
- *Comparison:* [Algebraic effects](/docs/comparisons/algebraic-effects) compares raising an error
  through the context with an effect handler.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
