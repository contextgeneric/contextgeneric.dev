---
title: '#[handle_error] — raise and wrap errors'
description: 'The attribute for CGP functions, providers, and modules that fail: raise_error!, .raise_error(), and .wrap_error(), with their forms and expansion.'
sidebar_label: '#[handle_error]'
sidebar_position: 1
slug: /reference/attributes/handle_error
---

# `#[handle_error]`

`#[handle_error]` is an attribute of [Context-Generic Programming (CGP)](/docs/) for a function that
can fail. It imports the [error type of the context](./index.md) as `Error`, and lets the body raise
and wrap errors with short calls.

```rust
use core::num::ParseIntError;
use std::{fs, io};

use cgp::prelude::*;

#[cgp_fn]
#[handle_error]
pub fn load_level(&self, path: &str) -> Result<u32, Error> {
    let text = fs::read_to_string(path)
        .raise_and_wrap_error::<io::Error>("cannot read {path}")?;
    let level = text.trim().parse::<u32>().raise_error::<ParseIntError>()?;

    if level > 3 {
        return Err(raise_error!("level {level} is above 3"));
    }

    Ok(level)
}
```

The context needs a provider for each error that the function raises. The
[overview](./index.md#example) wires them all to `anyhow` in one entry.

## Forms

Write the attribute once, below [`#[cgp_fn]`](../functions/cgp_fn.md),
[`#[cgp_impl]`](../components/cgp_impl.md), or [`#[cgp_module]`](../functions/cgp_module.md):

- **`#[handle_error]`** is enough when each call names its source type, as above.
- **`#[handle_error(io::Error, ParseIntError)]`** lists source types, for [calls that leave them
  out](#source-types).

The macros that define a trait, such as `#[cgp_component]`, reject the attribute, because their
methods have no body.

### The magic methods

Four calls are [magic methods](/docs/reference/glossary#magic-method), which the attribute rewrites:

| Call | What it gives |
| --- | --- |
| `raise_error!("fmt", ..)` | An `Error` from a message |
| `result.raise_error::<E>()` | The `Result`, with its error of type `E` raised into `Error` |
| `result.wrap_error("fmt", ..)` | The `Result`, with the message added to its `Error` |
| `result.raise_and_wrap_error::<E>("fmt", ..)` | Both, for a source of type `E` |

Use `.wrap_error(..)` on a `Result` that already has the error type of the context, such as that of
another CGP function:

```rust
#[cgp_fn]
#[uses(LoadLevel)]
#[handle_error]
pub fn load_user_level(&self, user: &str) -> Result<u32, Error> {
    self.load_level(&format!("users/{user}")).wrap_error("level of {user}")
}
```

With `anyhow`, a missing file then prints as follows:

```text
level of ada: cannot read users/ada: No such file or directory (os error 2)
```

The three method calls return a `Result`, so any method of `Result` can follow. This function gives
up the error and returns an `Option`:

```rust
#[cgp_fn]
#[handle_error]
pub fn load_text(&self, path: &str) -> Option<String> {
    fs::read_to_string(path).raise_error::<io::Error>().ok()
}
```

### Messages

A message is written as for `format!`, with a string literal first and captures such as `{path}`
inside it. Its arguments are evaluated only when there is an error. The literal has to be written
out, so `raise_error!(concat!("a", "b"))` is rejected.

The message reaches the provider as a [`FormattedArguments`](./formatted_arguments.md). The wiring
therefore decides how a message becomes an error, as it does for any other source type.

### Source types

The function needs a bound for each type that it raises. A call with the type in `::<..>` adds the
bound itself. A call without it takes the type from the `Result`, and the attribute has to list it:

```rust
#[cgp_fn]
#[handle_error(io::Error, ParseIntError)]
pub fn read_level(&self, path: &str) -> Result<u32, Error> {
    let text = fs::read_to_string(path).raise_error()?;
    text.trim().parse::<u32>().raise_error()
}
```

Both forms put the type into a bound outside the body, so the type has to be in scope there:

- **A type that the body imports** is not found, as [below](#errors). Import it at the top of the
  module.
- **A type with a lifetime** needs a declared one. Write `&'static str` for a literal, and
  `Misread<'a>` for a lifetime `'a` of the function.
- **A lifetime or type parameter of one method** in a `#[cgp_impl]` block or a module is not in
  scope on the impl. Leave the type out of the call. Then add
  `#[uses(for<'a> CanRaiseErrorWithContext<Misread<'a>>)]` for a lifetime, and
  `where Self: CanRaiseErrorWithContext<E>` on the method for a type.

A `#[cfg]` on a statement removes the call and leaves its bound. The source type has to exist in
every configuration, and the context needs a provider for it.

### Functions without a receiver

In a function with a receiver, such as `&self`, the calls go through
[`CanRaiseErrorWithContext`](./can_raise_error_with_context.md) and
[`CanWrapErrorWithContext`](./can_wrap_error_with_context.md), which give the provider the context.
A function without one uses [`CanRaiseError`](./can_raise_error.md) and
[`CanWrapError`](./can_wrap_error.md), and looks the same:

```rust
#[cgp_fn]
#[handle_error]
pub fn parse_level(text: &str) -> Result<u32, Error> {
    text.parse::<u32>().raise_error::<ParseIntError>()
}
```

It is called on the type, as `App::parse_level("2")`.

The receiver can be `&self`, `&mut self`, `self`, or an owned `Box<Self>`, `Rc<Self>`, or
`Arc<Self>`. A magic method under `Pin<&mut Self>` or `&Arc<Self>` fails with a missing `Borrow`
bound. Call the plain trait there, as `.map_err(Self::raise_error)` with
`#[uses(CanRaiseError<E>)]`.

### Providers and modules

On a `#[cgp_impl]` block, the attribute covers every method:

```rust
#[cgp_impl(new LoadLevelFromFile)]
#[handle_error]
impl LevelLoader {
    fn load_level(&self, #[implicit] level_path: &str) -> Result<String, Error> {
        fs::read_to_string(level_path).raise_error::<io::Error>()
    }
}
```

On a `#[cgp_module]`, it covers every function of the module:

```rust
#[cgp_module]
#[handle_error]
pub mod levels {
    use core::num::ParseIntError;

    pub fn parse_level(&self, text: &str) -> Result<u32, Error> {
        text.parse::<u32>().raise_error::<ParseIntError>()
    }

    pub fn parse_levels(&self, text: &str) -> Result<Vec<u32>, Error> {
        text.split(',')
            .map(|item| self.parse_level(item).wrap_error("level {item:?}"))
            .collect()
    }
}
```

Calls inside a closure are rewritten, as here, and so are those inside a macro such as `vec![a, b]`
or `println!(..)`. A nested `fn` or `impl` is left as it is, because it has its own `self`.

### The name `Error`

The attribute imports the error type as
[`#[use_type(HasErrorType.Error)]`](../abstract-types/use_type.md) does. A function that has its own
import of the error type keeps it. This can be `HasErrorType.{Error = AppError}`, which fixes the
type, or `HasErrorType.Error as AppError`, which renames it.

Inside the function, the import hides any other type named `Error`. Write `io::Error` in full there,
and not `Error` after a `use std::io::Error`.

## Expansion

Take this function:

```rust
#[cgp_fn]
#[handle_error]
pub fn check_level(&self, text: &str) -> Result<u32, Error> {
    let level = text.parse::<u32>().raise_and_wrap_error::<ParseIntError>("level {text}")?;

    if level > 3 {
        return Err(raise_error!("level {level} is above 3"));
    }

    Ok(level)
}
```

The macro writes each call as a `match` or as a direct call of the context, and collects the bounds
on the impl. The paths are shortened here:

```rust
pub trait CheckLevel: HasErrorType {
    fn check_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error>;
}

impl<__Context__> CheckLevel for __Context__
where
    Self: CanRaiseErrorWithContext<ParseIntError>
        + for<'__message> CanWrapErrorWithContext<FormattedArguments<'__message>>
        + for<'__message> CanRaiseErrorWithContext<FormattedArguments<'__message>>,
    Self: HasErrorType,
{
    fn check_level(&self, text: &str) -> Result<u32, <Self as HasErrorType>::Error> {
        let level = match text.parse::<u32>() {
            Ok(__value__) => Ok(__value__),
            Err(__error__) => Err(
                <Self as CanWrapErrorWithContext<_>>::wrap_error_with_context(
                    Borrow::<Self>::borrow(&self),
                    <Self as CanRaiseErrorWithContext<ParseIntError>>::raise_error_with_context(
                        Borrow::<Self>::borrow(&self),
                        __error__,
                    ),
                    FormattedArguments::new(format_args!("level {text}")),
                ),
            ),
        }?;

        if level > 3 {
            return Err(
                <Self as CanRaiseErrorWithContext<_>>::raise_error_with_context(
                    Borrow::<Self>::borrow(&self),
                    FormattedArguments::new(format_args!("level {level} is above 3")),
                ),
            );
        }

        Ok(level)
    }
}
```

Without a receiver, `raise_error` and `wrap_error` take the place of the two longer names, and the
context argument is gone. In a `#[cgp_impl]` block, the context parameter stands where `Self` stands
here, and the bounds are on the impl of the provider.

An error library that records where an error was raised, such as `eyre` with its `track-caller`
feature, records the line of the magic method.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
HandleErrorArgs -> ( Type ( `,` Type )* `,`? )?
```

## Errors

**A source type that nothing declares.** This function neither lists `ParseIntError` nor names it at
the call:

```rust
#[cgp_fn]
#[handle_error]
pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
    raw.parse::<u16>().raise_error()
}
```

The compiler suggests a bound on `__Context__`, a name that your code does not have.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the two ways to declare the type:

```text
error[E0277]: [CGP-E081] `.raise_error()` raises a source error type that `parse_port` does not declare
```

**A type that the body imports.** With `use core::num::ParseIntError;` inside the function,
`.raise_error::<ParseIntError>()` fails with `E0425`,
``cannot find type `ParseIntError` in this scope``. The type is used in a bound outside the body, so
move the `use` to the top of the module.

**A method of your own with the same name.** The attribute knows the calls only by their names. A
type `Gift` with a method `wrap_error` therefore gets the error handling instead, and the error is
``expected `Gift`, found `Result<_, _>` ``. Call such a method by its path, as
`Gift::wrap_error(&gift, "fragile")`.

**A use of `self` that the context also needs.** The calls borrow `self` after the `Result` was
computed, and before the message is built. Three errors of the borrow checker follow from this:

- `self.into_code().raise_error::<E>()` fails with `E0382`, because `self` is gone. Compute the
  `Result` from a reference.
- `raise_error!("next {}", self.next_id())` fails with `E0502` when `next_id` takes `&mut self`. Put
  the value into a `let` first.
- In a `&mut self` method, a `Result` that borrows from `self` cannot be returned straight from a
  magic method, also with `E0502`. Use `?` and return the value.

**A magic method passed to your own macro.** This is an open bug. A `macro_rules!` macro that writes
a function and takes its body as an `$body:expr` fails with
``E0424: cannot find value `self` in this scope`` when the body holds a magic method. Let your macro
write the magic method itself, or pass it the whole function. A `#[cgp_impl]` provider and a
function without a receiver are not affected.

Source:
[`handle_error/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/handle_error)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
