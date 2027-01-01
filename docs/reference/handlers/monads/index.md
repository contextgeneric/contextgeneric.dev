---
title: 'Attempts, and other chains that stop early'
sidebar_label: 'Overview'
sidebar_position: 0
slug: /reference/providers/monad
description: 'Run a list of attempts until one succeeds, or stop a chain at the first Err: PipeMonadic, its markers, and the case where PipeHandlers is enough.'
---

# Monads

With a monad, a chain of [handlers](../index.md) in [Context-Generic Programming (CGP)](/docs/)
decides after each step whether the next one runs. The most common use is a list of attempts, which
ends at the first one that succeeds.

## Example

A weather station gets its temperature in Celsius, or in Fahrenheit with an `F` behind it. Each
parser returns the text in an `Err` when it cannot read it, and the next one tries:

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::extra::monad::monadic::or_else::OrElseMonadic;
use cgp::extra::monad::providers::PipeMonadic;
use cgp::prelude::*;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, String> {
    text.parse().map_err(|_| text)
}

#[cgp_computer]
pub fn parse_fahrenheit(text: String) -> Result<f64, String> {
    let degrees = text.strip_suffix('F').and_then(|number| number.parse::<f64>().ok());

    match degrees {
        Some(degrees) => Ok((degrees - 32.0) / 1.8),
        None => Err(text),
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeMonadic<OrElseMonadic, Product![ParseCelsius, ParseFahrenheit]>,
    }
}

pub fn parse(text: &str) -> Result<f64, String> {
    App.compute(PhantomData::<()>, text.to_owned())
}
```

`parse("21.5")` and `parse("70.7F")` both return about `21.5`. `parse("warm")` returns
`Err("warm")`, since no parser can read it. An application with a third unit adds a parser to its
list.

## The monad markers

The first parameter of [`PipeMonadic`](./pipe_monadic.md) is a marker. It says which outputs go on
to the next step, and which end the chain:

| Marker | Goes on with | Stops at | As in plain Rust |
| --- | --- | --- | --- |
| `OrElseMonadic` | The value in an `Err` | The first `Ok` | `a.or_else(b).or_else(c)` |
| `AndThenMonadic` | The value in an `Ok` | The first `Err` | `a.and_then(b).and_then(c)` |
| `IdentMonadic` | The whole output | Nothing | `c(b(a))` |

Every step under the first two returns a `Result`, also the last one. Under `AndThenMonadic`, all
steps have the same error type, because no step converts an error, as a `?` would. Under
`OrElseMonadic`, they have the same type in `Ok`.

`AndThenMonadicTrans<M>` and `OrElseMonadicTrans<M>` look into [a `Result` inside another
one](./pipe_monadic.md#a-result-inside-a-result).

[Monadic handlers](/docs/concepts/monadic-handlers) explains the idea, and says what a monad is.

## When to use it

A chain that should only stop at the first error needs no monad. Wire
[`PipeHandlers`](../combinators/pipe_handlers.md) to a component that can fail:

| You want to | Use |
| --- | --- |
| Stop at the first error, for a [`TryComputer`](../components/try_computer.md) or a [`Handler`](../components/handler.md) | [`PipeHandlers`](../combinators/pipe_handlers.md) |
| Try several steps until one succeeds | `PipeMonadic` with `OrElseMonadic` |
| The same, where the attempts fail with the error of the context | [A promoted `PipeMonadic`](./pipe_monadic.md#attempts-with-the-error-of-the-context) |
| Stop a [`Computer`](../components/computer.md) at an `Err` that the context does not know as its error | `PipeMonadic` with `AndThenMonadic` |
| Stop for another type, such as at a `None` | [A monad of your own](./monadic_bind.md) |
| Try each variant of an enum | [`UseDispatch`](../../enum-dispatch/index.md) |

Inside a single function, `or_else`, `and_then`, and `?` are shorter than all of these.

## Rules for the group

- **Imports:** `PipeMonadic` comes from `cgp::extra::monad::providers`. The markers and the steps
  are in `cgp::extra::monad::monadic`, in the modules `and_then`, `or_else`, and `ident`. The traits
  are in `cgp::extra::monad::traits`.
- **The components:** a chain serves [`Computer`](../components/computer.md),
  [`TryComputer`](../components/try_computer.md),
  [`AsyncComputer`](../components/async_computer.md), and [`Handler`](../components/handler.md).
- **A marker has another meaning for a component that can fail,** because the error of the context
  is already [a `Result` around the output](./pipe_monadic.md#for-a-component-that-can-fail).

## The constructs

You write these in a wiring table:

| Construct | What it does |
| --- | --- |
| [`PipeMonadic`](./pipe_monadic.md) | Runs a list of steps, as its marker says |
| [`AndThen`](./and_then.md) | Runs one step on an `Ok`, in an ordinary chain |
| [`OrElse`](./or_else.md) | Runs one step on an `Err`, in an ordinary chain |

These are for a monad of your own:

| Construct | What it says |
| --- | --- |
| [`MonadicBind`](./monadic_bind.md) | Which step a marker puts between two others |
| [`MonadLayer`](./monad_layer.md) | Which value of an output goes on |
| [`MonadicTrans`](./monadic_trans.md) | What the marker becomes inside another one |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
