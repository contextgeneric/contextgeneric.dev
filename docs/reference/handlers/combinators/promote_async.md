---
title: 'PromoteAsync — a sync step in an async chain'
description: 'The CGP provider that offers a synchronous step where an async one is needed, for a TryComputer or a Computer, and what that means for a slow step.'
sidebar_label: 'PromoteAsync'
sidebar_position: 5
slug: /reference/providers/handler/promote_async
---

# `PromoteAsync`

`PromoteAsync` lets a synchronous step stand in an async chain. It is a single promotion among the
[combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/). A
[`TryComputer`](../components/try_computer.md) that you wrote yourself needs it, because no bundle
starts from one:

```rust
use core::num::ParseFloatError;

use cgp::extra::handler::{
    CanHandle, HandlerComponent, PipeHandlers, PromoteAsync, TryComputer, TryComputerComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub async fn read_sensor(path: String) -> Result<String, anyhow::Error> {
    Ok(tokio::fs::read_to_string(path).await?)
}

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

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.HandlerComponent:
            PipeHandlers<Product![ReadSensor, PromoteAsync<ParseCelsius>]>,
    }
}

pub async fn read(path: String) -> Result<f64, anyhow::Error> {
    App.handle(PhantomData::<()>, path).await
}
```

## Forms

```rust
pub struct PromoteAsync<Provider>(pub PhantomData<Provider>);
```

The component that the table asks for decides what `P` in `PromoteAsync<P>` has to be:

| It serves | `P` has to be |
| --- | --- |
| [`AsyncComputer`](../components/async_computer.md) | A [`Computer`](../components/computer.md) |
| [`Handler`](../components/handler.md) | A `TryComputer` |

A `Computer` becomes a `Handler` by two promotions, `PromoteAsync<Promote<P>>`, or by the bundle
[`PromoteComputer<P>`](./promote_computer.md).

**The step still runs without a pause.** `PromoteAsync` calls it inside an `async fn`, which has
nothing to await. A step that computes for a long time keeps its thread busy meanwhile, and the
other tasks on the thread wait. Move such work to a blocking task of the runtime, in a `Handler` of
your own.

Source:
[`promote_async.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote_async.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
