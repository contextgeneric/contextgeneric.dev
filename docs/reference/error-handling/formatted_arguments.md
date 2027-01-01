---
title: 'FormattedArguments — a message as an error'
description: 'The type of the messages that raise_error! and .wrap_error() pass to a CGP context, and how a provider turns one into an error.'
sidebar_label: 'FormattedArguments'
sidebar_position: 16
slug: /reference/types/formatted_arguments
---

# `FormattedArguments`

`FormattedArguments` holds a formatted message that becomes an error. In [Context-Generic
Programming (CGP)](/docs/), the calls of [`#[handle_error]`](./handle_error.md) pass each message to
the [error providers](./index.md) in this type.

You meet it in the wiring of an application, or in a provider that handles messages itself. This
provider stores the text in a variant:

```rust
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
use cgp::prelude::*;

#[derive(Debug, PartialEq)]
pub enum AppError {
    Message(String),
}

#[cgp_impl(new RaiseMessage)]
#[use_type(HasErrorType.{Error = AppError})]
impl<'a> ErrorRaiser<FormattedArguments<'a>> {
    fn raise_error(message: FormattedArguments<'a>) -> Error {
        AppError::Message(message.arguments.to_string())
    }
}
```

`raise_error!("port {port} is reserved")` then gives `AppError::Message` with that text. The
ready-made providers accept messages too. [`RaiseFrom`](./raise_from.md) does it through a
`From` impl.

## Forms

```rust
pub struct FormattedArguments<'a> {
    pub arguments: Arguments<'a>,
}

impl<'a> FormattedArguments<'a> {
    pub fn new(arguments: Arguments<'a>) -> Self;
}
```

The type is in the prelude. `Arguments` is the type that the standard `format_args!` gives, so the
text is not written anywhere until a provider asks for it. A provider that ignores the message never
formats it.

- **`Debug`** prints the text, without quotes.
- **`Display` and `Error`** are not implemented, and never will be. The type says so through
  [`ErrorImplKind`](./error_impl_kind.md) and [`DisplayImplKind`](./display_impl_kind.md), so that a
  provider can handle messages beside standard errors.
- **In a wiring key,** the lifetime is declared in front, as
  `@ErrorRaiserComponent.<'a> FormattedArguments<'a>`. In a check, write
  `FormattedArguments<'static>`.

## Errors

**A message kept in a variable.** `format_args!` borrows values that live only until the end of the
statement, so these two lines fail with `E0716`:

```rust
let message = FormattedArguments::new(format_args!("cannot open {file}"));
Err(Self::raise_error(message))
```

The compiler's note advises a `let` binding, which does not help here. Create the message inside the
call that takes it, as `raise_error!("cannot open {file}")` does.

Source:
[`formatted_arguments.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/types/formatted_arguments.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
