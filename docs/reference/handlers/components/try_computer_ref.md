---
title: 'TryComputerRef — check a borrowed input'
description: 'The CGP component for a synchronous step that borrows its input and can fail, and how the same provider serves callers with an owned input.'
sidebar_label: 'TryComputerRef'
sidebar_position: 7
slug: /reference/components/handler/try_computer_ref
---

# `TryComputerRef`

`TryComputerRef` is a [`TryComputer`](./try_computer.md) that borrows its input, among the [handler
components](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use core::num::ParseFloatError;

use cgp::extra::handler::{
    CanTryComputeRef, PromoteRef, TryComputerComponent, TryComputerRef, TryComputerRefComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new ParseCelsius)]
#[handle_error]
impl<Code> TryComputerRef<Code, str> {
    type Output = f64;

    fn try_compute_ref(&self, _code: PhantomData<Code>, text: &str) -> Result<f64, Error> {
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
        @cgp.extra.handler.TryComputerRefComponent: ParseCelsius,
        @cgp.extra.handler.TryComputerComponent: PromoteRef<ParseCelsius>,
    }
}

pub fn parse(text: &str) -> Result<f64, anyhow::Error> {
    App.try_compute_ref(PhantomData::<()>, text)
}
```

The last entry also lets `try_compute` take an owned `String`, through
[`PromoteRef`](../combinators/promote_ref.md).

## Forms

```rust
#[cgp_component(TryComputerRef)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputDelegate<Input>)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanTryComputeRef<Code, Input: ?Sized> {
    type Output;

    fn try_compute_ref(
        &self,
        _code: PhantomData<Code>,
        #[dispatch] input: &Input,
    ) -> Result<Self::Output, Error>;
}
```

Import the two traits and the key from `cgp::extra::handler`. The rules for a borrowed input are on
the page of [`ComputerRef`](./computer_ref.md#forms).

Source:
[`try_compute.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/try_compute.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
