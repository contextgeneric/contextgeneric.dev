---
title: 'Error handling with anyhow or your own type'
description: 'Raise errors, add messages to them, and connect them to anyhow or to an error type of your own: the constructs of CGP for errors, with one program.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Error handling

A function written with [Context-Generic Programming (CGP)](/docs/) returns an error type called
`Error`, and the application decides which type that is. The constructs on this page raise errors,
add messages to them, and connect them to a library such as `anyhow`.

## Example

`parse_port` can fail in two ways. It raises a message of its own, and it raises the error of
`str::parse` with a message in front:

```rust
use core::num::ParseIntError;

use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    if raw.is_empty() {
        return Err(raise_error!("no port given"));
    }

    raw.parse::<u16>()
        .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
    }
}
```

The last entry chooses `anyhow` for everything that concerns errors. It comes from the crate
[`cgp-error-anyhow`](/docs/projects/cgp-crates/error-backends/cgp-error-anyhow), which an
application adds beside `cgp`, as the tutorial [Handle Errors and
Log](/docs/tutorials/errors-and-logging) shows step by step. The function then returns an ordinary
`anyhow::Result`:

```rust
pub fn main() {
    if let Err(error) = App.parse_port("80a") {
        println!("{error:#}");
    }
}
```

```text
invalid port "80a": invalid digit found in string
```

## One error type for each context

The name `Error` stands for the error type of the [context](/docs/reference/glossary#context) that
the function is called on. For `App`, it is `anyhow::Error`. Every other function called on `App`
has the same error type, so an error passes from one to the next with `?`:

```rust
#[cgp_fn]
#[uses(ParsePort)]
#[use_type(HasErrorType.Error)]
pub fn parse_address(&self, host: &str, port: &str) -> Result<String, Error> {
    let port = self.parse_port(port)?;
    Ok(format!("{host}:{port}"))
}
```

`parse_address` raises nothing itself. It needs only the name `Error`, which
[`#[use_type]`](../abstract-types/use_type.md) imports from [`HasErrorType`](./has_error_type.md).

## Raising and wrapping

Two things can happen to an error before it reaches the caller:

- **Raising** turns an error of another type into `Error`. That other type is the *source type*, as
  `ParseIntError` is in the example.
- **Wrapping** adds a detail to an `Error`, such as the message "invalid port".

`parse_port` says what it raises and which detail it adds. The wiring of `App` names the
[provider](/docs/reference/glossary#provider) that does it. `UseAnyhowError` keeps the
`ParseIntError` as the cause of the new error, and adds the message as `anyhow` context.

The calls in `parse_port` are [magic methods](/docs/reference/glossary#magic-method):
`#[handle_error]` turns each one into a call of the context before the compiler sees it. [Modular
error handling](/docs/concepts/modular-error-handling) explains why the error type, the raising, and
the wrapping are separate choices.

## When to use it

Put [`#[handle_error]`](./handle_error.md) on each function or provider that raises or wraps an
error. A function whose error never depends on the application can return a fixed type, as
`Result<u16, ParseIntError>`, and needs nothing from this group.

The wiring depends on the error type that the application wants:

| Error type | What to wire |
| --- | --- |
| `anyhow::Error` | `UseAnyhowError`, as in the example. [The crates for `eyre` and for the standard library's boxed error](/docs/projects/cgp-crates/error-backends) work in the same way |
| An enum or a struct of your own | [`RaiseFrom`](./raise_from.md), which uses the `From` impls of your type |
| A type that holds only text | [`DisplayError`](./display_error.md) or [`DebugError`](./debug_error.md) |
| Any, in a test that has to stop at the first error | [`PanicOnError`](./panic_on_error.md) |

To treat one source type differently from the others, or to add a detail that the context holds,
wire [`CanRaiseError`](./can_raise_error.md#one-provider-for-each-source-type) or
[`CanRaiseErrorWithContext`](./can_raise_error_with_context.md) by themselves.

## Rules for the group

- **Imports:** the attribute, the five traits below, and `FormattedArguments` are in the prelude.
  The wiring keys are in `cgp::core::error`, and most providers in `cgp::extra::error`. `DebugError`
  and `DisplayError` need the feature `alloc` of `cgp`, which is off by default.
- **Sources that `UseAnyhowError` accepts:** messages, and every type that implements the standard
  `Error` trait and is `Send + Sync + 'static`. A `String` does not implement it, so raise text with
  `raise_error!("{text}")`. An `anyhow::Error` from other code does not implement it either, and
  needs [`ReturnError`](./return_error.md). For both,
  [`cargo cgp check`](/docs/tooling/cargo-cgp/check) says what is missing:

  ```text
  error[E0599]: [CGP-E003] `String` has no error kind: it does not implement `core::error::Error`
  ```

- **Calls with and without the context:** in a function with `&self`, the magic methods also pass
  the context to the provider, through the two components whose names end in `WithContext`. The
  ready-made providers serve both kinds of call. For a call with the context, they hand the error to
  the provider under the plain key, so that key needs an entry too.
- **One entry for everything, or one for each part:** the entry `@cgp.core.error` covers every path
  that starts with it. A second entry below it, such as `@cgp.core.error.wrapper`, fails with
  `E0119`. An application with several providers leaves the first entry out, and wires the error
  type, `@cgp.core.error.raiser`, and `@cgp.core.error.wrapper`.

## The constructs

These are for the functions and providers that fail:

| Construct | What it does |
| --- | --- |
| [`#[handle_error]`](./handle_error.md) | Lets a function or provider raise and wrap errors with short calls |
| [`HasErrorType`](./has_error_type.md) | Gives a context its one error type |
| [`CanRaiseError`](./can_raise_error.md) | Turns a source error into the error of the context |
| [`CanWrapError`](./can_wrap_error.md) | Adds a detail to an error of the context |
| [`CanRaiseErrorWithContext`](./can_raise_error_with_context.md) | Raises an error, and lets the provider read the context |
| [`CanWrapErrorWithContext`](./can_wrap_error_with_context.md) | Wraps an error, and lets the provider read the context |
| [`FormattedArguments`](./formatted_arguments.md) | Holds a formatted message, such as that of `raise_error!` |

These are the providers that an application names in its wiring:

| Provider | What it does |
| --- | --- |
| [`RaiseFrom`](./raise_from.md) | Raises a source through `From` |
| [`ReturnError`](./return_error.md) | Raises a source that already has the error type of the context |
| [`RaiseInfallible`](./raise_infallible.md) | Raises `Infallible`, the error of a step that cannot fail |
| [`DebugError`](./debug_error.md) | Raises or wraps with the `Debug` text of a value |
| [`DisplayError`](./display_error.md) | Raises or wraps with the `Display` text of a value |
| [`DiscardDetail`](./discard_detail.md) | Wraps by leaving the error as it is |
| [`PanicOnError`](./panic_on_error.md) | Panics in place of raising |
| [`RaiseErrorWithoutContext`](./raise_error_without_context.md) | Passes a raise with the context on to the plain raiser |
| [`WrapErrorWithoutContext`](./wrap_error_without_context.md) | Passes a wrap with the context on to the plain wrapper |

These help to write a provider that serves standard errors and messages alike:

| Trait | What it does |
| --- | --- |
| [`ErrorImplKind`](./error_impl_kind.md) | Says whether a type implements the standard `Error` trait |
| [`DisplayImplKind`](./display_impl_kind.md) | Says whether a type implements `Display` |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
