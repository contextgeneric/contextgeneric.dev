---
title: 'Sync, async, and fallible handlers'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The handler components of CGP, how to write a step that reads its context, how one provider serves several of them, and how to name several computations.'
---

# Handler components and macros

The handler components of [Context-Generic Programming (CGP)](/docs/) are the interfaces for one
step of a computation. They differ in whether the step can fail, is async, and borrows its input.

## Example

A weather station corrects each reading by an offset of its own. The step reads the offset from its
[context](/docs/reference/glossary#context), so it is written with
[`#[cgp_impl]`](../../components/cgp_impl.md):

```rust
use cgp::extra::handler::{
    CanCompute, CanHandle, Computer, ComputerComponent, HandlerComponent, PromoteComputer,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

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
        @cgp.extra.handler.ComputerComponent: Calibrate,
        @cgp.extra.handler.HandlerComponent: PromoteComputer<Calibrate>,
    }
}
```

`station.compute(PhantomData::<()>, 21.5)` returns the corrected value. The last entry offers the
same step to async code, as `station.handle(PhantomData::<()>, 21.5).await`.

## The components

Each component has a method on the context. `code` stands for the
[`PhantomData`](../../type-level/phantom_data.md) that names the computation:

| Component | The call | Returns | For a borrowed input |
| --- | --- | --- | --- |
| [`Computer`](./computer.md) | `compute(code, input)` | `Output` | [`ComputerRef`](./computer_ref.md) |
| [`TryComputer`](./try_computer.md) | `try_compute(code, input)` | `Result<Output, Error>` | [`TryComputerRef`](./try_computer_ref.md) |
| [`AsyncComputer`](./async_computer.md) | `compute_async(code, input).await` | `Output` | [`AsyncComputerRef`](./async_computer_ref.md) |
| [`Handler`](./handler.md) | `handle(code, input).await` | `Result<Output, Error>` | [`HandlerRef`](./handler_ref.md) |
| [`Producer`](./producer.md) | `produce(code)` | `Output` | |

The provider chooses the type `Output`. `Error` is the [error type of the
context](../../error-handling/has_error_type.md).

## One provider for several components

Write a step as the first component of the table that fits it. `Calibrate` neither fails nor waits,
so it is a `Computer`. Other providers, called promotions, then offer it as the more general
components.

A provider from [`#[cgp_computer]`](./cgp_computer.md) or [`#[cgp_producer]`](./cgp_producer.md)
has its promotions built in, and a table names it alone. For one that you wrote with `#[cgp_impl]`,
name the promotion in the table:

| You wrote | In the table | It serves |
| --- | --- | --- |
| A `Computer` | [`PromoteComputer<P>`](../combinators/promote_computer.md) | Every component with an input |
| A `Computer` whose `Output` is a `Result` | [`PromoteTryComputer<P>`](../combinators/promote_try_computer.md) | The same, and an `Err` is a failure |
| An `AsyncComputer` | [`PromoteAsyncComputer<P>`](../combinators/promote_async_computer.md) | `Handler` and the async borrowed ones |
| An `AsyncComputer` whose `Output` is a `Result` | [`PromoteHandler<P>`](../combinators/promote_handler.md) | The same, and an `Err` is a failure |
| A `TryComputer` | [`PromoteAsync<P>`](../combinators/promote_async.md) | `Handler` |
| A `Producer` | [`PromoteProducer<P>`](../combinators/promote_producer.md) | Every component with an input, which it ignores |
| A `Producer` whose `Output` is a `Result` | [`PromoteTryProducer<P>`](../combinators/promote_try_producer.md) | The same, and an `Err` is a failure |
| One with a borrowed input | [`PromoteRef<P>`](../combinators/promote_ref.md) | The same component with an owned input |

The component that you wrote takes the provider itself. The components for a borrowed input need a
step [that accepts a reference](./computer_ref.md#from-a-computer).

## Several computations

The code is a type of your own without data. It follows the component in the path, so each
computation has an entry:

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

pub struct Fahrenheit;
pub struct Kelvin;

#[cgp_computer]
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

#[cgp_computer]
pub fn to_kelvin(celsius: f64) -> f64 {
    celsius + 273.15
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent.Fahrenheit: ToFahrenheit,
        @cgp.extra.handler.ComputerComponent.Kelvin: ToKelvin,
    }
}
```

`App.compute(PhantomData::<Kelvin>, 21.5)` uses `ToKelvin`. An application with a single computation
passes `PhantomData::<()>`, or `NoCode` from `cgp::extra::handler`, which is the same value. The
type of the input can follow the code, as in `ComputerComponent.Kelvin.f64`. To choose by the input
alone, write `ComputerComponent.<Code> Code.f64`.

## When to use it

| You want to | Use |
| --- | --- |
| Turn a function into a step | [`#[cgp_computer]`](./cgp_computer.md) |
| Read a field or call a trait of the context in a step | `#[cgp_impl]`, with the first component that fits |
| Start a chain with a value, such as a default | [`#[cgp_producer]`](./cgp_producer.md) or [`Producer`](./producer.md) |
| Write generic code that accepts any step | A bound on [`CanHandle`](./handler.md) |
| Run a task without an input and an output | [`CanRun`](./runner.md) |
| Run such a task on another thread | [`CanSendRun`](./send_runner.md) |
| Let each application choose its clock, timers, or spawner | [`HasRuntime`](./has_runtime.md) |

## Rules for the group

- **Imports:** the handler components come from `cgp::extra::handler`, the runners from
  `cgp::extra::run`, and the runtime from `cgp::extra::runtime`. A caller needs the trait, such as
  `CanCompute`. A provider needs `Computer` and its key `ComputerComponent`.
- **Without `DefaultNamespace`,** the table names the key alone, as `ComputerComponent: Calibrate`.
  In a context that joins the namespace, such an entry
  [conflicts](../../namespaces/prefix.md#errors) (`E0119`), and so does `open ComputerComponent;`.
- **An enum as the input:** wire it to [`UseDispatch`](../../enum-dispatch/use_dispatch.md), and
  each payload to a step of its own.
- **Call the method on a value,** as `app.compute(..)`. Where `CanCompute` and `Computer` are both
  imported, `App::compute(&app, ..)` fails with `E0034`, `multiple applicable items in scope`. This
  holds for every component here, and a call on a provider can fail in the same way.
- **Older code** has a [`UseDelegate`](../../wiring/use_delegate.md) table for the code, or a
  [`UseInputDelegate`](../combinators/use_input_delegate.md) table for the input, in place of the
  longer paths.

## The constructs

The handler components:

| Construct | The step |
| --- | --- |
| [`Computer`](./computer.md) | Always succeeds |
| [`TryComputer`](./try_computer.md) | Can fail |
| [`Handler`](./handler.md) | Is async and can fail |
| [`Producer`](./producer.md) | Has no input |
| [`AsyncComputer`](./async_computer.md) | Is async and always succeeds |
| [`ComputerRef`](./computer_ref.md) | Is a `Computer` that borrows its input |
| [`TryComputerRef`](./try_computer_ref.md) | Is a `TryComputer` that borrows its input |
| [`HandlerRef`](./handler_ref.md) | Is a `Handler` that borrows its input |
| [`AsyncComputerRef`](./async_computer_ref.md) | Is an `AsyncComputer` that borrows its input |

The macros write a provider from a function:

| Construct | The function |
| --- | --- |
| [`#[cgp_computer]`](./cgp_computer.md) | Takes an input |
| [`#[cgp_producer]`](./cgp_producer.md) | Takes none |

The others are for tasks, and for the runtime:

| Construct | What it does |
| --- | --- |
| [`CanRun`](./runner.md) | Runs a task that a type names |
| [`CanSendRun`](./send_runner.md) | The same, with a future that can move to another thread |
| [`HasRuntime`](./has_runtime.md) | Gives generic code the runtime of the context |
| [`HasRuntimeType`](./has_runtime_type.md) | Names the type of that runtime |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
