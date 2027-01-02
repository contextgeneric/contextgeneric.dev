---
title: 'AsyncComputerRef — async, by reference'
description: 'The CGP component for an async step that borrows its input and cannot fail, with a provider that sends each line to the channel of a display.'
sidebar_label: 'AsyncComputerRef'
sidebar_position: 9
slug: /reference/components/handler/async_computer_ref
---

# `AsyncComputerRef`

`AsyncComputerRef` is an [`AsyncComputer`](./async_computer.md) that borrows its input, among the
[handler components](./index.md) of [Context-Generic Programming (CGP)](/docs/). This step sends a
line to a display, and says whether the display still listens:

```rust
use cgp::extra::handler::{AsyncComputerRef, AsyncComputerRefComponent, CanComputeAsyncRef};
use cgp::prelude::*;
use tokio::sync::mpsc::Sender;

#[cgp_impl(new SendLine)]
impl<Code> AsyncComputerRef<Code, str> {
    type Output = bool;

    async fn compute_async_ref(
        &self,
        _code: PhantomData<Code>,
        line: &str,
        #[implicit] display: &Sender<String>,
    ) -> bool {
        display.send(line.to_owned()).await.is_ok()
    }
}

#[derive(HasField)]
pub struct Station {
    pub display: Sender<String>,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.extra.handler.AsyncComputerRefComponent: SendLine,
    }
}

pub async fn show(station: &Station, line: &str) -> bool {
    station.compute_async_ref(PhantomData::<()>, line).await
}
```

## Forms

```rust
#[async_trait]
#[cgp_component(AsyncComputerRef)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputDelegate<Input>)]
#[derive_dispatch]
pub trait CanComputeAsyncRef<Code, Input: ?Sized> {
    type Output;

    async fn compute_async_ref(
        &self,
        _code: PhantomData<Code>,
        #[dispatch] input: &Input,
    ) -> Self::Output;
}
```

Import the two traits and the key from `cgp::extra::handler`. The rules for a borrowed input are on
the page of [`ComputerRef`](./computer_ref.md#forms).

Source:
[`async_computer.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/async_computer.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
