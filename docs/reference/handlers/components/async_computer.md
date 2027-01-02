---
title: 'AsyncComputer — an async step'
description: 'The CGP component for an async computation that cannot fail, with a provider that waits, and the ways to use a synchronous step in its place.'
sidebar_label: 'AsyncComputer'
sidebar_position: 5
slug: /reference/components/handler/async_computer
---

# `AsyncComputer`

`AsyncComputer` is the [handler component](./index.md) of [Context-Generic Programming
(CGP)](/docs/) for an async step that always succeeds. This one slows a chain down:

```rust
use core::time::Duration;

use cgp::extra::handler::{AsyncComputer, AsyncComputerComponent, CanComputeAsync};
use cgp::prelude::*;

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

        @cgp.extra.handler.AsyncComputerComponent: Throttle,
    }
}

pub async fn pass_on(station: &Station, celsius: f64) -> f64 {
    station.compute_async(PhantomData::<()>, celsius).await
}
```

## Forms

```rust
#[async_trait]
#[cgp_component(AsyncComputer)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputDelegate<Input>)]
#[derive_dispatch]
pub trait CanComputeAsync<Code, Input> {
    type Output;

    async fn compute_async(
        &self,
        _code: PhantomData<Code>,
        #[dispatch] input: Input,
    ) -> Self::Output;
}
```

Import `CanComputeAsync`, `AsyncComputer`, and the key `AsyncComputerComponent` from
`cgp::extra::handler`.

- **An `async fn` with [`#[cgp_computer]`](./cgp_computer.md)** is an `AsyncComputer`.
- **A [`Computer`](./computer.md)** serves here through
  [`PromoteAsync`](../combinators/promote_async.md), and
  [`UseField`](./computer.md#a-handler-in-a-field) passes the call on to a field.
- **Generic code cannot rely on a `Send` future,** since the trait does not promise one. The page of
  [`Handler`](./handler.md#spawning-a-handler) says what this means for a spawned task.

Source:
[`async_computer.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/async_computer.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
