---
title: 'PromoteHandler — from an async Result'
description: 'The CGP bundle that offers an async step which returns a Result as a Handler, with an Err as its failure. A Handler of your own does not need it.'
sidebar_label: 'PromoteHandler'
sidebar_position: 13
slug: /reference/providers/handler/promote_handler
---

# `PromoteHandler`

`PromoteHandler` makes a [`Handler`](../components/handler.md) of an
[`AsyncComputer`](../components/async_computer.md) that returns a `Result`. It is a bundle among the
[combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use core::time::Duration;

use cgp::extra::handler::{
    AsyncComputer, AsyncComputerComponent, CanHandle, HandlerComponent, PromoteHandler,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new ReadInTime)]
#[handle_error]
impl<Code> AsyncComputer<Code, String> {
    type Output = Result<String, Error>;

    async fn compute_async(
        &self,
        _code: PhantomData<Code>,
        path: String,
        #[implicit] limit: Duration,
    ) -> Result<String, Error> {
        match tokio::time::timeout(limit, tokio::fs::read_to_string(&path)).await {
            Ok(Ok(text)) => Ok(text),
            _ => Err(raise_error!("no reading from {path}")),
        }
    }
}

#[derive(HasField)]
pub struct Station {
    pub limit: Duration,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.AsyncComputerComponent: ReadInTime,
        @cgp.extra.handler.HandlerComponent: PromoteHandler<ReadInTime>,
    }
}

pub async fn read(station: &Station, path: String) -> Result<String, anyhow::Error> {
    station.handle(PhantomData::<()>, path).await
}
```

The name says what the bundle makes, and not what it starts from. A `Handler` that you write
yourself needs no promotion, and is the shorter form for a step like this one. The bundle is mostly
for an `async fn` with [`#[cgp_computer]`](../components/cgp_computer.md#async-functions) that
returns a `Result`, and is built in there.

## Forms

The bundle is a table with the three other async components:

```rust
delegate_components! {
    <Provider>
    new PromoteHandler<Provider> {
        AsyncComputerRefComponent: PromoteRef<Provider>,
        HandlerComponent: TryPromote<Provider>,
        HandlerRefComponent: PromoteRef<TryPromote<Provider>>,
    }
}
```

- **The error of the `Result`** has to be the
  [error type of the context](../../error-handling/has_error_type.md).
- **The entry for `AsyncComputerComponent`** takes the step itself, and gives the whole `Result` as
  the output.
- **With [`PromoteAsyncComputer`](./promote_async_computer.md) in its place,** the table compiles
  too, and `handle` returns `Ok(Err(..))` when the step fails.
- **The two entries for a borrowed input** need a step whose input is a reference, as for a
  [`ComputerRef`](../components/computer_ref.md#from-a-computer).

Source:
[`promote_all.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote_all.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
