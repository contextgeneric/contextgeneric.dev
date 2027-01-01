---
title: 'Chain computations in a wiring table'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'Write each step of a computation as a Rust function, and let an application chain, replace, and adapt the steps in its wiring table.'
---

# Handlers

A handler is one step of a computation: it takes an input and returns an output. In [Context-Generic
Programming (CGP)](/docs/), every step has the same interface, so an application can chain steps in
its wiring, and replace one without a change to the others.

## Example

A weather station reports its temperature as text. Three functions turn the text into a line for a
display, and the application runs them in a row:

```rust
use cgp::extra::handler::{CanTryCompute, PipeHandlers, TryComputerComponent};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

#[cgp_computer]
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

#[cgp_computer]
pub fn show_degrees(degrees: f64) -> String {
    format!("{degrees:.1}°")
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeHandlers<Product![ParseCelsius, ToFahrenheit, ShowDegrees]>,
    }
}

pub fn display(text: String) -> Result<String, anyhow::Error> {
    App.try_compute(PhantomData::<()>, text)
}
```

`display("21.5".to_owned())` returns `70.7°`. For a text that is not a number, the chain stops at
the first step and returns its error. An application that displays Celsius leaves `ToFahrenheit` out
of its list, and uses the same functions.

## The common interface

[`#[cgp_computer]`](./components/cgp_computer.md) turns each function into a
[provider](/docs/reference/glossary#provider), which has the name of the function in PascalCase. The
table can name it, as it names `ParseCelsius`.

All steps are called in the same way. `try_compute` takes the input, and before it a type that names
the computation. An application with a single computation uses `()` there. One with several gives
each [a name of its own](./components/index.md#several-computations).

Two steps fit together when the output of the first is the input of the second. The compiler checks
this for the whole list.

## Fallible and async steps

`parse_celsius` can fail, and the other two functions cannot. They stand in one list all the same,
since a step that never fails can serve where failure is allowed. In the same way, a synchronous
step can serve in an async chain. The opposite does not work: a step that fails or waits needs a
chain that allows it.

So there are four main forms of a handler, and an application chooses one for each computation:

| | Cannot fail | Can fail |
| --- | --- | --- |
| Synchronous | [`Computer`](./components/computer.md) | [`TryComputer`](./components/try_computer.md) |
| Async | [`AsyncComputer`](./components/async_computer.md) | [`Handler`](./components/handler.md) |

[Handlers](/docs/concepts/handlers) explains the idea, and the [expression
example](/docs/projects/cgp-examples/expression) is a program that is built from them.

## When to use it

Handlers are for computations that an application puts together. For a single operation, write a
function or a method:

| You want to | Use |
| --- | --- |
| Call one operation on a context | [`#[cgp_fn]`](../functions/cgp_fn.md) |
| Let each application choose how one operation works | A [component](../components/index.md) of your own |
| Chain steps, or replace one in a chain | [`PipeHandlers`](./combinators/pipe_handlers.md) |
| Give each variant of an enum a step of its own | [`UseDispatch`](../enum-dispatch/index.md) |
| The same for an enum inside a tuple, or behind a reference | The [dispatch combinators](./dispatch/index.md) |
| Stop a chain early for another reason than an error | The [monads](./monads/index.md) |
| Run a task that has no input and no output | [`CanRun`](./components/runner.md) |

A component of your own gives the operation a name and a signature, such as `app.notify(..)`. A
handler gives up both, and gets the chains in return.

## Rules for the group

- **Imports:** `#[cgp_computer]` and `#[cgp_producer]` are in the prelude. The other names come from
  `cgp::extra::handler`, the dispatch combinators from `cgp::extra::dispatch`, and the monads from
  the modules of `cgp::extra::monad`.
- **Paths:** in a context that joins `DefaultNamespace`, the handler components are wired below
  `@cgp.extra.handler`, as in the example.
- **One error type:** every step that fails returns the
  [error type of the context](../error-handling/has_error_type.md).
- **[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the step that does not fit.** With the
  last two steps of the example swapped, and a [check](../checking/check_components.md) of the
  entry, it reports:

  ```text
  `ToFahrenheit` implements `Computer` only with `Input = f64`, not `Input = String`
  ```

## The constructs

Each part has a page with a line on every construct:

| Part | Constructs |
| --- | --- |
| [Components and macros](./components/index.md) | [`Computer`](./components/computer.md), [`TryComputer`](./components/try_computer.md), [`Handler`](./components/handler.md), [`Producer`](./components/producer.md), [`AsyncComputer`](./components/async_computer.md), [`ComputerRef`](./components/computer_ref.md), [`TryComputerRef`](./components/try_computer_ref.md), [`HandlerRef`](./components/handler_ref.md), [`AsyncComputerRef`](./components/async_computer_ref.md), [`#[cgp_computer]`](./components/cgp_computer.md), [`#[cgp_producer]`](./components/cgp_producer.md), [`CanRun`](./components/runner.md), [`CanSendRun`](./components/send_runner.md), [`HasRuntime`](./components/has_runtime.md), [`HasRuntimeType`](./components/has_runtime_type.md) |
| [Combinators](./combinators/index.md) | [`PipeHandlers`](./combinators/pipe_handlers.md), [`ComposeHandlers`](./combinators/compose_handlers.md), [`ReturnInput`](./combinators/return_input.md), [`Promote`](./combinators/promote.md), [`PromoteAsync`](./combinators/promote_async.md), [`PromoteRef`](./combinators/promote_ref.md), [`TryPromote`](./combinators/try_promote.md), [`PromoteComputer`](./combinators/promote_computer.md), [`PromoteTryComputer`](./combinators/promote_try_computer.md), [`PromoteProducer`](./combinators/promote_producer.md), [`PromoteTryProducer`](./combinators/promote_try_producer.md), [`PromoteAsyncComputer`](./combinators/promote_async_computer.md), [`PromoteHandler`](./combinators/promote_handler.md), [`UseInputDelegate`](./combinators/use_input_delegate.md) |
| [Dispatch combinators](./dispatch/index.md) | [`MatchWithHandlers`](./dispatch/match_with_handlers.md), [`MatchFirstWithHandlers`](./dispatch/match_first_with_handlers.md), [`MatchWithValueHandlers`](./dispatch/match_with_value_handlers.md), [`MatchWithFieldHandlers`](./dispatch/match_with_field_handlers.md), [`ExtractFieldAndHandle`](./dispatch/extract_field_and_handle.md), [`HandleFieldValue`](./dispatch/handle_field_value.md), [`DowncastAndHandle`](./dispatch/downcast_and_handle.md), [`BuildWithHandlers`](./dispatch/build_with_handlers.md), [`BuildAndSetField`](./dispatch/build_and_set_field.md), [`BuildAndMerge`](./dispatch/build_and_merge.md), [`BuildAndMergeOutputs`](./dispatch/build_and_merge_outputs.md) |
| [Monads](./monads/index.md) | [`PipeMonadic`](./monads/pipe_monadic.md), [`BindOk`](./monads/bind_ok.md), [`BindErr`](./monads/bind_err.md), [`MonadicBind`](./monads/monadic_bind.md), [`ContainsValue`](./monads/contains_value.md), [`LiftValue`](./monads/lift_value.md), [`MonadicTrans`](./monads/monadic_trans.md) |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
