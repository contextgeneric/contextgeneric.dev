---
title: 'TryComputer — a step that can fail'
description: 'The CGP component for a synchronous computation that returns a Result in the error type of its context, with a provider that raises its own errors.'
sidebar_label: 'TryComputer'
sidebar_position: 2
slug: /reference/components/handler/try_computer
---

# `TryComputer`

`TryComputer` is the [handler component](./index.md) of [Context-Generic Programming (CGP)](/docs/)
for a step that can fail. Its error is the error type of the context.

```rust
use core::num::ParseFloatError;

use cgp::extra::handler::{CanTryCompute, TryComputer, TryComputerComponent};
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

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent: ParseCelsius,
    }
}

pub fn parse(text: String) -> Result<f64, anyhow::Error> {
    App.try_compute(PhantomData::<()>, text)
}
```

`ParseCelsius` does not name `anyhow`. With
[`#[handle_error]`](../../error-handling/handle_error.md), it raises the error of the parser in
whatever type the application uses.

## Forms

```rust
#[cgp_component(TryComputer)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputDelegate<Input>)]
#[derive_dispatch]
#[use_type(HasErrorType.Error)]
pub trait CanTryCompute<Code, Input> {
    type Output;

    fn try_compute(
        &self,
        _code: PhantomData<Code>,
        #[dispatch] input: Input,
    ) -> Result<Self::Output, Error>;
}
```

Import `CanTryCompute`, `TryComputer`, and the key `TryComputerComponent` from
`cgp::extra::handler`.

Most fallible steps are shorter as a function that returns a `Result`, with
[`#[cgp_computer]`](./cgp_computer.md#fallible-functions). Such a function has to return the error
type of the application itself, as `Result<f64, anyhow::Error>`. Write a `TryComputer` when the step
has to serve applications with different error types.

**The context needs an error type,** also where the step never fails. Without one,
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) reports:

```text
the abstract type `Error` of `HasErrorType` is not bound on `App`
```

Source:
[`try_compute.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/try_compute.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
