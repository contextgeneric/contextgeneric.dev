---
title: 'Handler — an async step that can fail'
description: 'The CGP component for async work that returns a Result, as a bound that every kind of step can meet, and what a spawned task needs beside it.'
sidebar_label: 'Handler'
sidebar_position: 3
slug: /reference/components/handler/handler
---

# `Handler`

`Handler` is the [handler component](./index.md) of [Context-Generic Programming (CGP)](/docs/) for
an async step that can fail, such as reading a file. A synchronous step can stand in its chain:

```rust
use std::io;

use cgp::extra::handler::{CanHandle, Handler, HandlerComponent, PipeHandlers};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new ReadSensor)]
#[handle_error]
impl<Code> Handler<Code, String> {
    type Output = String;

    async fn handle(&self, _tag: PhantomData<Code>, path: String) -> Result<String, Error> {
        tokio::fs::read_to_string(&path)
            .await
            .raise_and_wrap_error::<io::Error>("cannot read the sensor {path}")
    }
}

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.HandlerComponent: PipeHandlers<Product![ReadSensor, ParseCelsius]>,
    }
}

pub async fn read(path: String) -> Result<f64, anyhow::Error> {
    App.handle(PhantomData::<()>, path).await
}
```

## Forms

```rust
#[async_trait]
#[cgp_component(Handler)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputDelegate<Input>)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanHandle<Code, Input> {
    type Output;

    async fn handle(
        &self,
        _tag: PhantomData<Code>,
        #[dispatch] input: Input,
    ) -> Result<Self::Output, Error>;
}
```

Import `CanHandle`, `Handler`, and the key `HandlerComponent` from `cgp::extra::handler`. As for a
[`TryComputer`](./try_computer.md#forms), the context needs an error type.

### A bound for any step

Each other kind of step [can be promoted](./index.md#one-provider-for-several-components) to a
`Handler`. Generic code that asks for `CanHandle` therefore accepts them all:

```rust
pub async fn run_all<App, Code>(
    app: &App,
    inputs: Vec<String>,
) -> Result<Vec<App::Output>, App::Error>
where
    App: CanHandle<Code, String>,
{
    let mut outputs = Vec::new();

    for input in inputs {
        outputs.push(app.handle(PhantomData::<Code>, input).await?);
    }

    Ok(outputs)
}
```

### Spawning a handler

A spawner such as `tokio::spawn` needs a future that is `Send`. With a known context, as `App`
above, the compiler looks into the provider and sees whether it is. Generic code knows only the
trait, which does not promise it, so `tokio::spawn` fails there with
`future cannot be sent between threads safely`. [Recovering `Send`
bounds](/docs/concepts/send-bounds) has the way around. For a task without an input,
[`CanSendRun`](./send_runner.md) is ready to use.

Source:
[`handler.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/handler.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
