---
title: 'TryPromote — a failure as a value'
description: 'The CGP provider that turns the error of a step into an ordinary Result, so that the next step can handle it, and a returned Result into a failure.'
sidebar_label: 'TryPromote'
sidebar_position: 7
slug: /reference/providers/handler/try_promote
---

# `TryPromote`

`TryPromote` turns the failure of a step into an ordinary value, and the reverse. It is a single
promotion among the [combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/). With
it, the next step of a chain can handle an error:

```rust
use core::num::ParseFloatError;

use cgp::extra::handler::{
    CanCompute, ComputerComponent, PipeHandlers, TryComputer, TryComputerComponent, TryPromote,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new ParseCelsius)]
#[handle_error]
impl<Code> TryComputer<Code, String> {
    type Output = f64;

    fn try_compute(&self, _code: PhantomData<Code>, text: String) -> Result<f64, Error> {
        text.trim()
            .parse::<f64>()
            .raise_and_wrap_error::<ParseFloatError>("invalid reading {text:?}")
    }
}

#[cgp_computer]
pub fn show_reading(reading: Result<f64, anyhow::Error>) -> String {
    match reading {
        Ok(celsius) => format!("{celsius:.1}°"),
        Err(error) => format!("no reading ({error})"),
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.ComputerComponent:
            PipeHandlers<Product![TryPromote<ParseCelsius>, ShowReading]>,
    }
}

pub fn display(text: String) -> String {
    App.compute(PhantomData::<()>, text)
}
```

`display("warm".to_owned())` returns `no reading (invalid reading "warm")`. The chain is a
[`Computer`](../components/computer.md), since no step can end it early.

A parser that is a function with [`#[cgp_computer]`](../components/cgp_computer.md) needs no
`TryPromote` here. In the chain of a `Computer`, it returns its whole `Result`.

## Forms

```rust
pub struct TryPromote<Provider>(pub PhantomData<Provider>);
```

The component that the table asks for decides the direction:

| It serves | `P` has to be | The `Result` of `P` |
| --- | --- | --- |
| `Computer` | A [`TryComputer`](../components/try_computer.md) | Becomes the output |
| [`AsyncComputer`](../components/async_computer.md) | A [`Handler`](../components/handler.md) | Becomes the output |
| `TryComputer` | A `Computer` that returns a `Result` | Becomes success or failure |
| `Handler` | An `AsyncComputer` that returns a `Result` | Becomes success or failure |

All four need the [error type of the context](../../error-handling/has_error_type.md). In the last
two rows, the `Result` of `P` has to have this error type. Another one fails at the check with
`E0271`. For these two rows there are also the bundles
[`PromoteTryComputer`](./promote_try_computer.md) and [`PromoteHandler`](./promote_handler.md).

Source:
[`try_promote.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/try_promote.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
