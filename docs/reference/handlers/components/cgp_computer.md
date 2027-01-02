---
title: '#[cgp_computer] — a step from a function'
sidebar_label: '#[cgp_computer]'
sidebar_position: 10
slug: /reference/macros/cgp_computer
description: 'Turn a Rust function into a step of a computation that a CGP wiring table can name: its input and output, fallible and async functions, and the errors.'
---

# `#[cgp_computer]`

`#[cgp_computer]` turns a function into a step that a wiring table of [Context-Generic Programming
(CGP)](/docs/) can name, for the [handler components](./index.md).

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[cgp_computer]
pub fn mean(low: f64, high: f64) -> f64 {
    (low + high) / 2.0
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: Mean,
    }
}

pub fn daily_mean(low: f64, high: f64) -> f64 {
    App.compute(PhantomData::<()>, (low, high))
}
```

The function stays as it is, and `mean(4.0, 11.0)` still calls it.

## Forms

The attribute stands on a free function. The provider gets the name of the function in PascalCase,
here `Mean`. Name it yourself with an argument, as `#[cgp_computer(MeanOfTwo)]`. Do this also when a
type of that name exists, as for `fn circle(radius: f64) -> Circle`. The macro would declare a
second `Circle` (`E0428`).

- **One parameter** is the input of the step. Several are a tuple, as above, and none gives the
  input `()`. A parameter can have a pattern.
- **The return type** is the output. Each type in it has to be `pub`, also where the function is
  private, because the provider always is (`E0446`).
- **Generic parameters and a `where` clause** go to the provider. The arguments have to
  decide each parameter, so `fn parse<T: FromStr>(text: String) -> Option<T>` is refused. Give it
  another argument, `_target: PhantomData<T>`.
- **Not accepted** are `impl Trait`, in the parameters or the output, and an `unsafe fn`.

**The function has no access to the context.** It has no `self`, and cannot have
[`#[implicit]`](../../fields/implicit.md) arguments. For a step that reads a field, write the
[provider](./index.md#example) yourself.

### Fallible functions

A function that returns `Result<T, E>` gives a step that can fail. In a chain of a
[`TryComputer`](./try_computer.md) or a [`Handler`](./handler.md), an `Err` ends the chain:

```rust
#[cgp_computer]
pub fn checked_mean(low: f64, high: f64) -> Result<f64, anyhow::Error> {
    anyhow::ensure!(low <= high, "{low} is above {high}");

    Ok((low + high) / 2.0)
}
```

- **The error has to be that of the context,** here `anyhow::Error`. Another one fails at the check,
  with an `E0271` that has both types. To serve contexts with different errors, write a
  [`TryComputer`](./try_computer.md) that raises its own.
- **`compute` returns the whole `Result`,** as its output.
- **Write out `Result<T, E>`.** The macro reads only the words of a type, and cannot tell what an
  alias stands for. It refuses `Result<T>`, as with `use anyhow::Result`. A type that starts with
  another name, such as `anyhow::Result<T>`, is [an ordinary value](#errors).

### Async functions

An `async fn` gives an [`AsyncComputer`](./async_computer.md). It serves the async components alone.

### The components that it serves

A table can name the provider for these components:

| The function | With an owned input | With a borrowed input |
| --- | --- | --- |
| Is not async | `Computer`, `TryComputer`, `AsyncComputer`, `Handler` | `ComputerRef`, `TryComputerRef`, `AsyncComputerRef`, `HandlerRef` |
| Is async | `AsyncComputer`, `Handler` | `AsyncComputerRef`, `HandlerRef` |

The last column holds only for a function with one parameter, which accepts a reference:

- **`&T`, `&str`, or `&[T]`** does, if the output borrows nothing from it.
- **A type parameter** does when a reference meets its bounds. `value: T` with `T: Display` works
  for a `u64`, since a `&u64` has `Display` too. With `T: Into<u64>` it does not. Take a `&T` there.
- **An owned type,** as `celsius: f64`, does not.

The fallible components need an [error type](./try_computer.md#forms) on the context.

## Expansion

The macro keeps the function, and adds a provider and a table. For `mean`:

```rust
#[cgp_new_provider]
impl<__Context__, __Code__> Computer<__Context__, __Code__, (f64, f64)> for Mean {
    type Output = f64;

    fn compute(
        _context: &__Context__,
        _code: PhantomData<__Code__>,
        (arg_0, arg_1): (f64, f64),
    ) -> Self::Output {
        mean(arg_0, arg_1)
    }
}

delegate_components! {
    Mean {
        [
            ComputerRefComponent,
            TryComputerComponent,
            TryComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
            HandlerComponent,
            HandlerRefComponent,
        ] -> PromoteComputer<Self>,
    }
}
```

The macro then expands these two as well, as
[`#[cgp_new_provider]`](../../components/cgp_provider.md) and
[`delegate_components!`](../../wiring/delegate_components.md) do. The table lists all components,
also those that the function [cannot serve](#the-components-that-it-serves).

The function decides what is written:

| The function | The impl | The promotion |
| --- | --- | --- |
| `fn(..) -> T` | `Computer` | [`PromoteComputer`](../combinators/promote_computer.md) |
| `fn(..) -> Result<T, E>` | `Computer` | [`PromoteTryComputer`](../combinators/promote_try_computer.md) |
| `async fn(..) -> T` | `AsyncComputer` | [`PromoteAsyncComputer`](../combinators/promote_async_computer.md) |
| `async fn(..) -> Result<T, E>` | `AsyncComputer` | [`PromoteHandler`](../combinators/promote_handler.md) |

For an `async fn`, the table has the three async components that are left.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
CgpComputerArgs -> IDENTIFIER?
```

A function whose name has no PascalCase form, such as `_2d`, needs the argument.

## Errors

**An error that counts as a success.** This function compiles, and `try_compute` returns
`Ok(Err(..))` when it fails:

```rust
#[cgp_computer]
pub fn parse(text: String) -> anyhow::Result<f64> {
    Ok(text.trim().parse()?)
}
```

The same holds for `io::Result<T>`, `core::result::Result<T, E>`, and an alias of your own. Write
`Result<f64, anyhow::Error>`.

**`missing lifetime in associated type`.** This is an open bug. In `fn first(text: &str) -> &str`,
Rust fills in the lifetime, and the macro does not. Write
`fn first<'a>(text: &'a str) -> &'a str`. For the same reason, an argument `Cow<str>` has to be
written as `Cow<'_, str>`.

**`expected function, found ..`** (`E0618`). The macro uses `arg_0`, `arg_1`, `_context`, and
`_code` as names of parameters, and these hide a function with the same name. Rename the function.

Source:
[`cgp_computer/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-extra-core/src/types/cgp_computer)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
