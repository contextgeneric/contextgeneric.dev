---
title: 'MonadicTrans — a monad inside another'
sidebar_label: 'MonadicTrans'
sidebar_position: 6
slug: /reference/traits/monad/monadic_trans
description: 'The CGP trait that names the form of a monad inside another one, which a monad of your own needs for the components that can fail.'
---

# `MonadicTrans`

`MonadicTrans` names the form that a marker takes inside another one. A [monad of your
own](./monadic_bind.md) in [Context-Generic Programming (CGP)](/docs/) needs it to serve a
[component that can fail](./pipe_monadic.md#for-a-component-that-can-fail), where the error of the
context is around each output. This is the monad for `Option` again, in its full form:

```rust
use cgp::extra::handler::{CanTryCompute, Computer, ComputerComponent, TryComputerComponent};
use cgp::extra::monad::monadic::ident::IdentMonadic;
use cgp::extra::monad::providers::PipeMonadic;
use cgp::extra::monad::traits::{MonadLayer, MonadicBind, MonadicTrans};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

pub struct OptionMonadic;

pub struct OptionMonadicTrans<M>(pub PhantomData<M>);

pub struct OnSome<M, Cont>(pub PhantomData<(M, Cont)>);

impl<Cont> MonadicBind<Cont> for OptionMonadic {
    type Bound = OnSome<IdentMonadic, Cont>;
}

impl<M> MonadicTrans<M> for OptionMonadic {
    type Stacked = OptionMonadicTrans<M>;
}

impl<M, Cont> MonadicBind<Cont> for OptionMonadicTrans<M>
where
    M: MonadicBind<OnSome<M, Cont>>,
{
    type Bound = M::Bound;
}

#[cgp_provider]
impl<Context, Code, T, U, M, Cont> Computer<Context, Code, Option<T>> for OnSome<M, Cont>
where
    Cont: Computer<Context, Code, T>,
    M: MonadLayer<Cont::Output, Value = Option<U>>,
{
    type Output = Cont::Output;

    fn compute(context: &Context, code: PhantomData<Code>, input: Option<T>) -> Cont::Output {
        match input {
            Some(value) => Cont::compute(context, code, value),
            None => M::lift(None),
        }
    }
}
```

The step now has the outer marker `M` as a parameter. When it stops, it uses the
[`MonadLayer`](./monad_layer.md) of `M` to make the whole output, such as an `Ok(None)`. A chain for
a `TryComputer` can use the marker:

```rust
#[cgp_computer]
pub fn read_line(path: String) -> Result<Option<String>, anyhow::Error> {
    Ok(std::fs::read_to_string(path)?.lines().next().map(str::to_owned))
}

#[cgp_computer]
pub fn parse_number(line: String) -> Result<Option<f64>, anyhow::Error> {
    Ok(Some(line.parse()?))
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeMonadic<OptionMonadic, Product![ReadLine, ParseNumber]>,
    }
}

pub fn read_number(path: String) -> Result<Option<f64>, anyhow::Error> {
    App.try_compute(PhantomData::<()>, path)
}
```

For an empty file, `read_number` returns `Ok(None)`. For a missing one, it returns the error.

## Forms

```rust
pub trait MonadicTrans<M> {
    type Stacked;
}
```

`Self` is the inner marker, and `M` the outer one. `Stacked` is the marker for both. For
`AndThenMonadic` it is `AndThenMonadicTrans<M>`, for `OrElseMonadic` it is `OrElseMonadicTrans<M>`,
and for `IdentMonadic` it is `M`.

For a component that can fail, `PipeMonadic` uses the form of the marker inside `AndThenMonadic`.
For a [`Handler`](../components/handler.md), the step also needs an impl of
[`AsyncComputer`](../components/async_computer.md).

Source:
[`monadic_trans.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-monad/src/traits/monadic_trans.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
