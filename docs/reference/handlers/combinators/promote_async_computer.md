---
title: 'PromoteAsyncComputer — from an async step'
description: 'The CGP bundle that offers an async step which always succeeds as a Handler, so that it can stand in a chain whose other steps can fail.'
sidebar_label: 'PromoteAsyncComputer'
sidebar_position: 12
slug: /reference/providers/handler/promote_async_computer
---

# `PromoteAsyncComputer`

`PromoteAsyncComputer` offers an [`AsyncComputer`](../components/async_computer.md) as a
[`Handler`](../components/handler.md). It is a bundle among the [combinators](./index.md) of
[Context-Generic Programming (CGP)](/docs/).

```rust
use core::time::Duration;

use cgp::extra::handler::{
    AsyncComputer, AsyncComputerComponent, CanHandle, HandlerComponent, PipeHandlers,
    PromoteAsyncComputer,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

#[cgp_impl(new Throttle)]
impl<Code, Input> AsyncComputer<Code, Input> {
    type Output = Input;

    async fn compute_async(
        &self,
        _code: PhantomData<Code>,
        input: Input,
        #[implicit] pause: Duration,
    ) -> Input {
        tokio::time::sleep(pause).await;
        input
    }
}

#[derive(HasField)]
pub struct Station {
    pub pause: Duration,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.HandlerComponent:
            PipeHandlers<Product![ParseCelsius, PromoteAsyncComputer<Throttle>]>,
    }
}

pub async fn read(station: &Station, text: String) -> Result<f64, anyhow::Error> {
    station.handle(PhantomData::<()>, text).await
}
```

An `async fn` with [`#[cgp_computer]`](../components/cgp_computer.md#async-functions) has the bundle
built in.

## Forms

The bundle is a table with the three other async components:

```rust
delegate_components! {
    <Provider>
    new PromoteAsyncComputer<Provider> {
        AsyncComputerRefComponent: PromoteRef<Provider>,
        HandlerComponent: Promote<Provider>,
        HandlerRefComponent: PromoteRef<Promote<Provider>>,
    }
}
```

- **A synchronous component** has no entry, because it could not wait for the step.
- **The entry for `AsyncComputerComponent`** takes the step itself.
- **A step that returns a `Result`** needs [`PromoteHandler`](./promote_handler.md), which makes an
  `Err` the failure.
- **The two entries for a borrowed input** need a step whose input is a reference, as for a
  [`ComputerRef`](../components/computer_ref.md#from-a-computer).

Source:
[`promote_all.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote_all.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
