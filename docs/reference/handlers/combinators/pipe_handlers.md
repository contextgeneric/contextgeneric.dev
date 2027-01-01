---
title: 'PipeHandlers — a chain of steps'
description: 'The CGP provider that runs a list of steps one after another: what the steps need, how to start with a value or a borrowed input, and how to share a chain.'
sidebar_label: 'PipeHandlers'
sidebar_position: 1
slug: /reference/providers/handler/pipe_handlers
---

# `PipeHandlers`

`PipeHandlers` runs a list of steps, and gives the output of each to the next. It is the
[combinator](./index.md) of [Context-Generic Programming (CGP)](/docs/) that makes one
[handler](../index.md) of several.

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
use cgp::prelude::*;

#[cgp_computer]
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

#[cgp_computer]
pub fn show_degrees(degrees: f64) -> String {
    format!("{degrees:.1}°")
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![ToFahrenheit, ShowDegrees]>,
    }
}

pub fn display(celsius: f64) -> String {
    App.compute(PhantomData::<()>, celsius)
}
```

`display(21.5)` returns `70.7°`.

## Forms

```rust
pub struct PipeHandlers<Providers>(pub PhantomData<Providers>);
```

`Providers` is a [`Product!`](../../type-level/product.md) list. The steps run from left to right,
and all of them get the same context and the same code. The input of each step has to be the output
of the one before it. A list of one step is that step.

A chain can be a [`Computer`](../components/computer.md), a
[`TryComputer`](../components/try_computer.md), an
[`AsyncComputer`](../components/async_computer.md), or a [`Handler`](../components/handler.md). The
table decides which, and each step has to be [of the same
kind](./index.md#one-kind-for-the-whole-chain). A chain that can fail ends at the first error, and
the later steps do not run.

### A chain with a name

A type alias names a chain, so that several tables can use it. It can have a parameter for a step,
and can itself be a step of another chain:

```rust
pub type Display<Convert> = PipeHandlers<Product![ParseCelsius, Convert, ShowDegrees]>;
```

One application wires `Display<ToFahrenheit>`. Another leaves the conversion out, as
[`Display<ReturnInput>`](./return_input.md).

### A value at the start

A chain can begin with a value of its own. A function with
[`#[cgp_producer]`](../components/cgp_producer.md) can stand first in the list as it is, and a
[`Producer`](../components/producer.md) that you wrote yourself inside
[`PromoteProducer`](./promote_producer.md). The chain then accepts any input, such as `()`. In a
later place, a producer replaces the value that the steps before it have computed.

### A borrowed input

A chain of two or more steps cannot serve a component for a borrowed input by itself. Put
[`PromoteRef`](./promote_ref.md) around the whole chain. Its first step then gets the reference:

```rust
use cgp::extra::handler::{CanComputeRef, ComputerRefComponent, PipeHandlers, PromoteRef};

#[cgp_computer]
pub fn mean(readings: &[f64]) -> f64 {
    readings.iter().sum::<f64>() / readings.len() as f64
}

pub struct Archive;

delegate_components! {
    Archive {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerRefComponent:
            PromoteRef<PipeHandlers<Product![Mean, ShowDegrees]>>,
    }
}
```

`Archive.compute_ref(PhantomData::<()>, readings.as_slice())` leaves the readings with the caller.

## Expansion

`PipeHandlers` has no code for running a step. It forwards every component to a nest of
[`ComposeHandlers`](./compose_handlers.md), which each run two:

```rust
delegate_components! {
    <Component, Provider, Providers: ComposeProviders<Provider = Provider>>
    PipeHandlers<Providers> {
        Component: Provider,
    }
}
```

The private trait `ComposeProviders` builds the nest. For `Product![A, B, C]`, it is
`ComposeHandlers<A, ComposeHandlers<B, C>>`, which you may see in an error.

## Errors

**Two steps that do not fit** are named in the message, as the
[page of the group](../index.md#rules-for-the-group) shows. A frequent cause is a fallible function
in a chain that cannot fail. The next step then gets the whole `Result`:

```text
`ToFahrenheit` implements `Computer` only with `Input = f64`, not `Input = Result<f64, anyhow::Error>`
```

Wire the chain as a `TryComputer` instead.

**An empty list.** `PipeHandlers<Product![]>` is not a handler, and the message does not say so:

```text
the trait bound `Product![]: handler::providers::pipe::ComposeProviders` is not satisfied
```

For a chain that does nothing, write [`ReturnInput`](./return_input.md).

Source:
[`pipe.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/pipe.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
