---
title: 'Chain the steps of a computation'
sidebar_label: 'Handlers'
sidebar_position: 3
slug: /concepts/handlers
description: 'Why the steps of a computation share one interface in CGP, so that an application can chain and replace them, and how async and fallible steps fit in one chain.'
---

# Handlers

A weather station sends its temperature as text. Three functions turn the text into a line for a
display, and a fourth one calls them:

```rust
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

pub fn show_degrees(degrees: f64) -> String {
    format!("{degrees:.1}°")
}

pub fn display(text: String) -> Result<String, anyhow::Error> {
    let celsius = parse_celsius(text)?;
    Ok(show_degrees(to_fahrenheit(celsius)))
}
```

`display` decides which steps run, and also how they are connected. A `?` follows the step that can
fail. A station that shows Celsius needs another `display`. When one step becomes async, each
function that calls it changes too.

In [Context-Generic Programming (CGP)](/docs/), such a step is a **handler**. It takes an input and
returns an output, and every handler has the same interface. An application can therefore chain
steps in its [wiring](/docs/reference/glossary#wiring), and replace one without a change to the
others.

## A chain in the wiring

The attribute [`#[cgp_computer]`](/docs/reference/macros/cgp_computer) makes a handler of a
function. The function stays as it is:

```rust
#[cgp_computer]
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}
```

With the same attribute on the other two, each function also has a
[provider](/docs/reference/glossary#provider) with its name in PascalCase. An application lists the
providers in the order in which they run:

```rust
use cgp::extra::handler::{CanTryCompute, PipeHandlers, TryComputerComponent};
use cgp_error_anyhow::UseAnyhowError;

pub struct FahrenheitApp;

delegate_components! {
    FahrenheitApp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeHandlers<Product![ParseCelsius, ToFahrenheit, ShowDegrees]>,
    }
}

pub struct CelsiusApp;

delegate_components! {
    CelsiusApp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeHandlers<Product![ParseCelsius, ShowDegrees]>,
    }
}

pub fn display(text: String) -> Result<String, anyhow::Error> {
    FahrenheitApp.try_compute(PhantomData::<()>, text)
}
```

[`PipeHandlers`](/docs/reference/providers/handler/pipe_handlers) gives the output of each step to
the next one. For the text `21.5`, `FahrenheitApp` returns `70.7°` and `CelsiusApp` returns `21.5°`.
For a text that is not a number, both return the error of `parse_celsius`, and the later steps do
not run.

The compiler checks that the steps fit together. With `ShowDegrees` before `ToFahrenheit`, a
[check](../core-ideas/check-traits.md) of the entry fails, and [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) says why:

```text
`ToFahrenheit` implements `Computer` only with `Input = f64`, not `Input = String`
```

## The common interface

A provider can also be written by hand, and then shows the whole interface. This step corrects a
reading by an offset that belongs to the station:

```rust
use cgp::extra::handler::{Computer, ComputerComponent, PromoteComputer};

#[cgp_impl(new Calibrate)]
impl<Code> Computer<Code, f64> {
    type Output = f64;

    fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
        celsius + offset
    }
}
```

A step has four parts:

- **The input,** here an `f64`, is a parameter of the trait. So one provider can accept several
  types.
- **The output** is chosen by the provider, as the type `Output`. The next step in a chain has to
  accept this type.
- **The [context](/docs/reference/glossary#context)** is `self`. The step can read its fields, as it
  reads `offset` here, and call its other components.
- **The code** is a type that names the computation. `Calibrate` accepts every code.

The code is for applications with more than one computation. A station that shows a reading and also
stores it defines two empty types, and has an entry for each:

```rust
pub struct Show;
pub struct Store;

#[derive(HasField)]
pub struct Station {
    pub offset: f64,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent.Show:
            PipeHandlers<Product![ParseCelsius, PromoteComputer<Calibrate>, ShowDegrees]>,
        @cgp.extra.handler.TryComputerComponent.Store:
            PipeHandlers<Product![ParseCelsius, PromoteComputer<Calibrate>]>,
    }
}
```

`station.try_compute(PhantomData::<Show>, text)` returns the line for the display, and the same call
with `Store` returns the number. An application with a single computation passes
`PhantomData::<()>`, as `display` does.

## Steps of different kinds

Not every step needs the same things. `to_fahrenheit` always succeeds at once. Another step can
fail, or has to wait for a file. There are four kinds of handlers, and a component for each:

| | Cannot fail | Can fail |
| --- | --- | --- |
| Synchronous | [`Computer`](/docs/reference/components/handler/computer) | [`TryComputer`](/docs/reference/components/handler/try_computer) |
| Async | [`AsyncComputer`](/docs/reference/components/handler/async_computer) | [`Handler`](/docs/reference/components/handler/handler) |

A single kind would be simpler, but it would have to be `Handler`, the only one that allows both an
error and an `await`. Then even an addition would need an async caller, and a context with an error
type.

With four kinds, each step is written as the simplest one that fits it. A step can always stand
where more is allowed. One that never fails can serve as one that may fail, since its result is
always an `Ok`. One that returns at once can serve as an async step. The opposite does not work: a
step that can fail still fails in every chain.

This is why `ToFahrenheit` can stand in a chain of `TryComputer`s. `#[cgp_computer]` writes the
conversion to the other kinds. `Calibrate` is written by hand, so the table names the conversion, as
`PromoteComputer<Calibrate>`. Such a conversion is called a **promotion**.

Each kind also has a form that borrows its input, such as
[`ComputerRef`](/docs/reference/components/handler/computer_ref). A
[`Producer`](/docs/reference/components/handler/producer) has no input, and can supply the first
value of a chain.

## Chains that take another path

`PipeHandlers` runs every step, or stops at an error. Two other forms use the same steps:

- **Several attempts:** a chain can try one step after another until one succeeds, such as two
  sensors of which one may be broken. [Monadic handlers](./monadic-handlers.md) explains this form.
- **An enum as the input:** each variant can have a step of its own, as [Dispatching on enum
  variants](../choosing-implementations/dispatching.md) explains. The handler components already
  have the attribute that this needs.

## The limits of a chain

- **A step sees only the output of the step before it.** The line for the display cannot show the
  original text, because `ParseCelsius` has replaced it. A value that a later step needs has to stay
  in the output, or belong to the context.
- **The calls have general names.** `app.try_compute(PhantomData::<Show>, text)` says less than
  `app.show_reading(text)`. For an operation that is not a step of a chain, a [component of your
  own](../core-ideas/consumer-and-provider-traits.md) is clearer.
- **Every step that fails uses the [error type](../application-code/modular-error-handling.md) of
  the context.** A function that returns `anyhow::Error` fits only into a context with this error.
- **An async chain waits for each step before it starts the next.** Whether its future can move to
  another thread is not part of the interface. [Recovering `Send`
  bounds](../application-code/send-bounds.md) shows how to get this guarantee.

## Where to go next

- [Handlers](/docs/reference/handlers) in the reference has every component and combinator, and says
  when to use them.
- [Type-level DSLs](./type-level-dsls.md) shows codes that describe a whole program.
- *In practice:* [`http_checksum_cli`](/docs/projects/hypershell/examples/http-checksum-cli) chains
  three command-line programs, each of them a handler.
- *Comparison:* [Algebraic effects](/docs/comparisons/algebraic-effects) sets handlers beside the
  effect handlers of other languages.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
