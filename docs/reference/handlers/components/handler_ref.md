---
title: 'HandlerRef — async work on a borrow'
description: 'The CGP component for an async step that borrows its input and can fail, such as reading the file at a path that the caller keeps.'
sidebar_label: 'HandlerRef'
sidebar_position: 8
slug: /reference/components/handler/handler_ref
---

# `HandlerRef`

`HandlerRef` is a [`Handler`](./handler.md) that borrows its input, among the [handler
components](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use std::io;

use cgp::extra::handler::{CanHandleRef, HandlerRef, HandlerRefComponent};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new ReadSensor)]
#[handle_error]
impl<Code> HandlerRef<Code, str> {
    type Output = String;

    async fn handle_ref(&self, _tag: PhantomData<Code>, path: &str) -> Result<String, Error> {
        tokio::fs::read_to_string(path)
            .await
            .raise_and_wrap_error::<io::Error>("cannot read the sensor {path}")
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.HandlerRefComponent: ReadSensor,
    }
}

pub async fn read(path: &str) -> Result<String, anyhow::Error> {
    App.handle_ref(PhantomData::<()>, path).await
}
```

## Forms

```rust
#[async_trait]
#[cgp_component(HandlerRef)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputDelegate<Input>)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanHandleRef<Code, Input: ?Sized> {
    type Output;

    async fn handle_ref(
        &self,
        _tag: PhantomData<Code>,
        #[dispatch] input: &Input,
    ) -> Result<Self::Output, Error>;
}
```

Import the two traits and the key from `cgp::extra::handler`. The rules for a borrowed input are on
the page of [`ComputerRef`](./computer_ref.md#forms), and those for a spawned future on that of
[`Handler`](./handler.md#spawning-a-handler).

Source:
[`handler.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/handler.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
