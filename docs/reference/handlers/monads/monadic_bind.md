---
title: 'MonadicBind — a monad of your own'
sidebar_label: 'MonadicBind'
sidebar_position: 4
slug: /reference/traits/monad/monadic_bind
description: 'The CGP trait that makes a type a marker for PipeMonadic, with a monad for Option as the example, and what each further use of it needs.'
---

# `MonadicBind`

`MonadicBind` makes a type a marker for [`PipeMonadic`](./pipe_monadic.md). Implement it for a
[monad](./index.md) of your own in [Context-Generic Programming (CGP)](/docs/). This one goes on
with the value of a `Some`, and stops at `None`:

```rust
use cgp::extra::handler::{CanCompute, Computer, ComputerComponent};
use cgp::extra::monad::providers::PipeMonadic;
use cgp::extra::monad::traits::MonadicBind;
use cgp::prelude::*;

pub struct OptionMonadic;

pub struct OnSome<Cont>(pub PhantomData<Cont>);

impl<Cont> MonadicBind<Cont> for OptionMonadic {
    type Bound = OnSome<Cont>;
}

#[cgp_provider]
impl<Context, Code, T, U, Cont> Computer<Context, Code, Option<T>> for OnSome<Cont>
where
    Cont: Computer<Context, Code, T, Output = Option<U>>,
{
    type Output = Option<U>;

    fn compute(context: &Context, code: PhantomData<Code>, input: Option<T>) -> Option<U> {
        Cont::compute(context, code, input?)
    }
}

#[cgp_computer]
pub fn first_word(text: String) -> Option<String> {
    text.split_whitespace().next().map(str::to_owned)
}

#[cgp_computer]
pub fn parse_number(word: String) -> Option<f64> {
    word.parse().ok()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeMonadic<OptionMonadic, Product![FirstWord, ParseNumber]>,
    }
}

pub fn leading_number(text: &str) -> Option<f64> {
    App.compute(PhantomData::<()>, text.to_owned())
}
```

## Forms

```rust
pub trait MonadicBind<Provider> {
    type Bound;
}
```

`Self` is the marker, and `Provider` is the rest of the chain. `Bound` is the step that gets the
output of the step before it, and decides whether the rest runs. For the markers of CGP, it is an
[`AndThen`](./and_then.md), an [`OrElse`](./or_else.md), or `Provider` itself under `IdentMonadic`.

The example is all that a chain for a `Computer` needs. Each further use needs one thing more:

| The use | What it needs |
| --- | --- |
| For an [`AsyncComputer`](../components/async_computer.md) | An impl of `AsyncComputer` for the step |
| A marker of CGP around it, as `AndThenMonadicTrans<OptionMonadic>` | [`MonadLayer`](./monad_layer.md) |
| For a [`TryComputer`](../components/try_computer.md), or inside another marker | [`MonadicTrans`](./monadic_trans.md), and a step that knows the marker around it |
| For a [`Handler`](../components/handler.md) | The last two rows, and the first |

Source:
[`bind.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-monad/src/traits/bind.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
