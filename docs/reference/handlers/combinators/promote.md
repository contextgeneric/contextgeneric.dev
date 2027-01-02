---
title: 'Promote — Ok around an output'
description: 'The CGP provider that offers a step where failure is allowed, as Ok of its output, or a value where a step with an input is needed.'
sidebar_label: 'Promote'
sidebar_position: 4
slug: /reference/providers/handler/promote
---

# `Promote`

`Promote` lets a step that always succeeds stand where failure is allowed. It is a single promotion
among the [combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::handler::{
    CanTryCompute, Computer, ComputerComponent, PipeHandlers, Promote, TryComputerComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

#[cgp_impl(new Calibrate)]
impl<Code> Computer<Code, f64> {
    type Output = f64;

    fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
        celsius + offset
    }
}

#[derive(HasField)]
pub struct Station {
    pub offset: f64,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeHandlers<Product![ParseCelsius, Promote<Calibrate>]>,
    }
}

pub fn correct(station: &Station, text: String) -> Result<f64, anyhow::Error> {
    station.try_compute(PhantomData::<()>, text)
}
```

The bundle [`PromoteComputer<Calibrate>`](./promote_computer.md) does the same here, and chooses the
promotion for you.

## Forms

```rust
pub struct Promote<Provider>(pub PhantomData<Provider>);
```

The component that the table asks for decides what `Promote<P>` does:

| It serves | `P` has to be | What it does |
| --- | --- | --- |
| [`TryComputer`](../components/try_computer.md) | A [`Computer`](../components/computer.md) | Returns the output in `Ok` |
| [`Handler`](../components/handler.md) | An [`AsyncComputer`](../components/async_computer.md) | Awaits the output, and returns it in `Ok` |
| `Computer` | A [`Producer`](../components/producer.md) | Ignores the input, and returns the value |

For the first two, the context needs an
[error type](../../error-handling/has_error_type.md).

- **From a `Computer` to a `Handler`,** it takes two promotions, `PromoteAsync<Promote<P>>`.
- **A whole chain** can be promoted at once, as `Promote<PipeHandlers<Product![A, B]>>`.
- **An output that is a `Result`** is an ordinary value here. `try_compute` returns `Ok(Err(..))`
  for it when the step fails. Use [`TryPromote`](./try_promote.md) for such a step.

Source:
[`promote.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
