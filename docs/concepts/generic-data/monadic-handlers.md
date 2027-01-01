---
title: 'Try several steps until one succeeds'
sidebar_label: 'Monadic handlers'
sidebar_position: 4
slug: /concepts/monadic-handlers
description: 'How a chain of steps decides after each one whether to go on: a list of attempts, a chain that ends at the first error, and why both are the same idea, a monad.'
---

# Monadic handlers

A weather station gets its temperature as text, in Celsius or in Fahrenheit with an `F` behind it.
Two functions each read one of the forms. When a function cannot read the text, it gives it back in
the `Err`:

```rust
pub fn parse_celsius(text: String) -> Result<f64, String> {
    text.parse().map_err(|_| text)
}

pub fn parse_fahrenheit(text: String) -> Result<f64, String> {
    let degrees = text.strip_suffix('F').and_then(|number| number.parse::<f64>().ok());

    match degrees {
        Some(degrees) => Ok((degrees - 32.0) / 1.8),
        None => Err(text),
    }
}

pub fn parse(text: String) -> Result<f64, String> {
    parse_celsius(text).or_else(parse_fahrenheit)
}
```

`or_else` runs the second function only when the first one has failed, with the value from its
`Err`. Each application that accepts other forms needs another `parse`.

In [Context-Generic Programming (CGP)](/docs/), an application [chains steps in its
wiring](./handlers.md). This page is about chains in which the result of a step decides whether the
next one runs.

## A list of attempts

With [`#[cgp_computer]`](/docs/reference/macros/cgp_computer) on both functions, a table can name
them as `ParseCelsius` and `ParseFahrenheit`.
[`PipeMonadic`](/docs/reference/providers/monad/pipe_monadic) tries them in their order:

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::extra::monad::monadic::or_else::OrElseMonadic;
use cgp::extra::monad::providers::PipeMonadic;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeMonadic<OrElseMonadic, Product![ParseCelsius, ParseFahrenheit]>,
    }
}

pub fn parse_reading(text: &str) -> Result<f64, String> {
    App.compute(PhantomData::<()>, text.to_owned())
}
```

`21.5` and `70.7F` both give about `21.5`. For `warm`, the result is the `Err` of the last attempt.
An application with a third form adds a function to its list.

The usual chain, [`PipeHandlers`](/docs/reference/providers/handler/pipe_handlers), cannot do this.
It gives the whole output of a step to the next one. `ParseFahrenheit` would get a `Result`, and it
takes a `String`.

## The rule between two steps

`OrElseMonadic` is a marker, a type without data. It says what happens between two steps. CGP has
three such markers, and each corresponds to a way to call functions in plain Rust:

| Marker | The next step gets | The chain ends at | In plain Rust |
| --- | --- | --- | --- |
| `OrElseMonadic` | The value in an `Err` | The first `Ok` | `a.or_else(b).or_else(c)` |
| `AndThenMonadic` | The value in an `Ok` | The first `Err` | `a.and_then(b).and_then(c)` |
| `IdentMonadic` | The whole output | The last step | `c(b(a))` |

The steps of a chain do not contain the rule. Here, the same step stands three times in a chain that
ends at the first error:

```rust
use cgp::extra::monad::monadic::and_then::AndThenMonadic;

#[cgp_computer]
pub fn increment(value: u8) -> Result<u8, &'static str> {
    value.checked_add(1).ok_or("overflow")
}

pub struct Counter;

delegate_components! {
    Counter {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeMonadic<AndThenMonadic, Product![Increment, Increment, Increment]>,
    }
}
```

`Counter` computes `Ok(4)` for `1`. For `254`, the first step returns `Ok(255)` and the second one
the error. The third does not run.

The rule that connects two steps in this way is called a **monad**, which gives the page its name.
The word comes from functional programming. A monad can also be a rule of your own, such as one that
goes on with a `Some` and ends at a `None`, and [the
reference](/docs/reference/traits/monad/monadic_bind) shows how to write it.

## When an ordinary chain is enough

The most common rule is to stop at the first error, and it seldom needs a monad. A chain that is
wired as a [`TryComputer`](/docs/reference/components/handler/try_computer) or a
[`Handler`](/docs/reference/components/handler/handler) can fail with the error of its context.
`PipeHandlers` then stops at the first `Err` by itself, as [Handlers](./handlers.md) shows.

`AndThenMonadic` is for a `Computer`, where a `Result` is an output like any other. This is useful
for an `Err` that is no error of the application, such as the text that `parse_celsius` gives back.

For the two components that can fail, the markers mean something else. The error of the context
always ends the chain, and the marker is about a second `Result` inside the first. To go on after an
error of the context, write the chain for a `Computer`, and [promote
it](/docs/reference/providers/monad/pipe_monadic#attempts-with-the-error-of-the-context).

## The limits

- **All steps agree on the type that ends the chain.** Under `OrElseMonadic`, each attempt returns
  the same type in its `Ok`. Under `AndThenMonadic`, each has the same error type. A `?` in a
  function would convert the error, and a chain does not.
- **An attempt has to hand on what the next one needs.** `parse_celsius` gives the text back in its
  `Err`. A function that returns only a message loses it.
- **The rule is the same between all steps.** For a chain that changes its rule in the middle, put
  one chain as a step into another.

Within one function, `or_else`, `and_then`, and `?` are shorter. A chain in the wiring helps when
applications have different lists.

## Where to go next

- [Monads](/docs/reference/providers/monad) in the reference has the markers, the imports, and the
  chains for each component.
- [Handlers](./handlers.md) explains the steps themselves.
- [Dispatching on enum variants](../choosing-implementations/dispatching.md) is for attempts that
  each test one variant of an enum. It needs no list.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
