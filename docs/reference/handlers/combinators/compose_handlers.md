---
title: 'ComposeHandlers — two steps in a row'
description: 'The CGP provider that runs one step and gives its output to a second, which a PipeHandlers list turns into and which shows up in error messages.'
sidebar_label: 'ComposeHandlers'
sidebar_position: 2
slug: /reference/providers/handler/compose_handlers
---

# `ComposeHandlers`

`ComposeHandlers` runs one step, and gives its output to a second. It is a
[combinator](./index.md) of [Context-Generic Programming (CGP)](/docs/) that you usually meet in an
error, because a [`PipeHandlers`](./pipe_handlers.md) list turns into it.

```rust
use cgp::extra::handler::{CanCompute, ComposeHandlers, ComputerComponent};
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

        @cgp.extra.handler.ComputerComponent: ComposeHandlers<ToFahrenheit, ShowDegrees>,
    }
}

pub fn display(celsius: f64) -> String {
    App.compute(PhantomData::<()>, celsius)
}
```

`PipeHandlers<Product![ToFahrenheit, ShowDegrees]>` does the same, and takes more steps without
nesting.

## Forms

```rust
pub struct ComposeHandlers<ProviderA, ProviderB>(pub PhantomData<(ProviderA, ProviderB)>);
```

It is a [`Computer`](../components/computer.md), a [`TryComputer`](../components/try_computer.md),
an [`AsyncComputer`](../components/async_computer.md), or a [`Handler`](../components/handler.md) if
both of its steps are. The code for a `Computer` shows what the two have to agree on:

```rust
#[cgp_provider]
impl<Context, Code, Input, ProviderA, ProviderB> Computer<Context, Code, Input>
    for ComposeHandlers<ProviderA, ProviderB>
where
    ProviderA: Computer<Context, Code, Input>,
    ProviderB: Computer<Context, Code, ProviderA::Output>,
{
    type Output = ProviderB::Output;

    fn compute(context: &Context, code: PhantomData<Code>, input: Input) -> Self::Output {
        let intermediary = ProviderA::compute(context, code, input);
        ProviderB::compute(context, code, intermediary)
    }
}
```

The two that can fail return an error of the first step without running the second. They need the
[error type of the context](../../error-handling/has_error_type.md).

It does not serve the components for a borrowed input by itself. Put
[`PromoteRef`](./pipe_handlers.md#a-borrowed-input) around it, as for a list.

Source:
[`compose.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/compose.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
