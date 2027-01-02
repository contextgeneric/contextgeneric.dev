---
title: 'Chain and adapt handlers'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'How to chain steps of different kinds in a CGP wiring table, which promotion offers a step as another kind, and how to make a step optional.'
---

# Handler combinators

The combinators of [Context-Generic Programming (CGP)](/docs/) build a
[handler](../index.md) from other handlers. They chain steps, and let a step of one kind stand where
another kind is needed.

## Example

A weather station reads its sensor from a file. The chain has an async step, a step that can fail,
and a step that reads the [context](/docs/reference/glossary#context):

```rust
use cgp::extra::handler::{
    CanHandle, Computer, ComputerComponent, HandlerComponent, PipeHandlers, PromoteComputer,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub async fn read_sensor(path: String) -> Result<String, anyhow::Error> {
    Ok(tokio::fs::read_to_string(path).await?)
}

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

#[cgp_impl(new Calibrate)]
impl<Code> Computer<Code, f64> {
    type Output = f64;

    fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
        celsius + offset
    }
}

#[derive(HasField)]
pub struct Station {
    pub offset: f64,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.HandlerComponent:
            PipeHandlers<Product![ReadSensor, ParseCelsius, PromoteComputer<Calibrate>]>,
    }
}

pub async fn measure(station: &Station, path: String) -> Result<f64, anyhow::Error> {
    station.handle(PhantomData::<()>, path).await
}
```

`measure` returns the corrected value, or the error of the first step that fails.

## One kind for the whole chain

The table wires the chain as a [`Handler`](../components/handler.md), so each of its steps has to be
a `Handler` too. `ReadSensor` and `ParseCelsius` come from
[`#[cgp_computer]`](../components/cgp_computer.md), which adds the other kinds to a function by
itself. `Calibrate` is written by hand, and is only a [`Computer`](../components/computer.md). In
the chain, `PromoteComputer<Calibrate>` stands for it, and is a `Handler` that runs `Calibrate`.

Such an adapter is called a **promotion**. A step that can fail or that waits still does so inside
one.

## Bundles and single promotions

A **bundle**, such as `PromoteComputer`, offers a step as every other kind that it can be. Use a
bundle when there is one for your step. [A
table](../components/index.md#one-provider-for-several-components) says which bundle belongs to
which step.

A bundle is made of single promotions, which change one property each. They are for the cases that
no bundle has, and you meet them in errors:

| The step `P` is | It is needed as | Write |
| --- | --- | --- |
| A `Computer` | `TryComputer` | [`Promote<P>`](./promote.md) |
| A `Computer` | `AsyncComputer` | [`PromoteAsync<P>`](./promote_async.md) |
| A `Computer` | `Handler` | `PromoteAsync<Promote<P>>` |
| A `TryComputer` | `Handler` | `PromoteAsync<P>` |
| An `AsyncComputer` | `Handler` | `Promote<P>` |
| A `Producer` | `Computer` | `Promote<P>` |
| A `Computer` that returns a `Result` | `TryComputer` | [`TryPromote<P>`](./try_promote.md) |
| An `AsyncComputer` that returns a `Result` | `Handler` | `TryPromote<P>` |
| A step with a borrowed input | The same with an owned input | [`PromoteRef<P>`](./promote_ref.md) |

## When to use it

| You want to | Use |
| --- | --- |
| Run steps one after another | [`PipeHandlers`](./pipe_handlers.md) |
| Put a step that you wrote by hand into a chain of another kind | Its [bundle](../components/index.md#one-provider-for-several-components) |
| Put a [`TryComputer`](../components/try_computer.md) into an async chain | [`PromoteAsync`](./promote_async.md), since it has no bundle |
| Give the next step the error of this one, in place of ending the chain | [`TryPromote`](./try_promote.md) |
| Let an application leave a step out of a chain that several share | [`ReturnInput`](./return_input.md) |
| Put a step that borrows its input into a chain | [`PromoteRef`](./promote_ref.md) |

A chain of functions alone needs only `PipeHandlers`.

## Rules for the group

- **Imports:** every combinator comes from `cgp::extra::handler`.
- **The error type:** a chain that can fail needs the
  [error type of the context](../../error-handling/has_error_type.md), and every step returns this
  type.
- **A missing promotion** shows at the [check](../../checking/check_components.md) of the entry.
  Without `PromoteComputer` in the example, [`cargo cgp check`](/docs/tooling/cargo-cgp/check)
  reports:

  ```text
  `Calibrate` is not a provider of `Handler`
  ```

## The constructs

For chains:

| Construct | What it does |
| --- | --- |
| [`PipeHandlers`](./pipe_handlers.md) | Runs a list of steps |
| [`ComposeHandlers`](./compose_handlers.md) | Runs two steps, and is what a list becomes |
| [`ReturnInput`](./return_input.md) | Passes its input on |

The bundles, by the step that they start from:

| Construct | The step |
| --- | --- |
| [`PromoteComputer`](./promote_computer.md) | A `Computer` |
| [`PromoteTryComputer`](./promote_try_computer.md) | A `Computer` that returns a `Result` |
| [`PromoteProducer`](./promote_producer.md) | A `Producer` |
| [`PromoteTryProducer`](./promote_try_producer.md) | A `Producer` that returns a `Result` |
| [`PromoteAsyncComputer`](./promote_async_computer.md) | An `AsyncComputer` |
| [`PromoteHandler`](./promote_handler.md) | An `AsyncComputer` that returns a `Result` |

The single promotions:

| Construct | What it changes |
| --- | --- |
| [`Promote`](./promote.md) | The step counts as one that can fail, or ignores an input |
| [`PromoteAsync`](./promote_async.md) | The step counts as async |
| [`TryPromote`](./try_promote.md) | A `Result` becomes a failure, or the reverse |
| [`PromoteRef`](./promote_ref.md) | An owned input becomes a borrowed one, or the reverse |

For older code:

| Construct | What it does |
| --- | --- |
| [`UseInputDelegate`](./use_input_delegate.md) | Chooses a step by the type of the input, from a table of its own |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
