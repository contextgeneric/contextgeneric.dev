---
title: 'ReturnInput — a step that does nothing'
description: 'The CGP provider that returns its input as it is, so that an application can leave a step out of a chain that several applications share.'
sidebar_label: 'ReturnInput'
sidebar_position: 3
slug: /reference/providers/handler/return_input
---

# `ReturnInput`

`ReturnInput` is the step that returns its input. With this [combinator](./index.md) of
[Context-Generic Programming (CGP)](/docs/), an application leaves a step out of a shared chain:

```rust
use cgp::extra::handler::{CanTryCompute, PipeHandlers, ReturnInput, TryComputerComponent};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

#[cgp_computer]
pub fn show_degrees(degrees: f64) -> String {
    format!("{degrees:.1}°")
}

pub type Display<Convert> = PipeHandlers<Product![ParseCelsius, Convert, ShowDegrees]>;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent: Display<ReturnInput>,
    }
}

pub fn display(text: String) -> Result<String, anyhow::Error> {
    App.try_compute(PhantomData::<()>, text)
}
```

An application for readers in the United States would wire `Display<ToFahrenheit>`. This one shows
the reading as it comes, and `display("21.5".to_owned())` returns `21.5°`.

## Forms

```rust
pub struct ReturnInput;
```

It is a [`Computer`](../components/computer.md), a [`TryComputer`](../components/try_computer.md),
an [`AsyncComputer`](../components/async_computer.md), and a [`Handler`](../components/handler.md),
for an input of any type. It has no form for a borrowed input, since
[such a step cannot return what it borrows](../components/computer_ref.md#forms).

Source:
[`return_input.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/return_input.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
