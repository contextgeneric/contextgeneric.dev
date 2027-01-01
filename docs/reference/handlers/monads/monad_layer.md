---
title: 'MonadLayer — the value that goes on'
sidebar_label: 'MonadLayer'
sidebar_position: 5
slug: /reference/traits/monad/monad_layer
description: 'The CGP trait that says which value of an output goes on in a monadic chain, and how a value becomes an output again, for nested results.'
---

# `MonadLayer`

`MonadLayer` says which value of an output goes on, and how to make an output from such a value.
Implement it for a [monad of your own](./monadic_bind.md) in [Context-Generic Programming
(CGP)](/docs/), so that a [marker with `Trans`](./pipe_monadic.md#a-result-inside-a-result) can
stand around it. `OptionMonadic` and `OnSome` are those of the page on `MonadicBind`:

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::extra::monad::monadic::and_then::AndThenMonadicTrans;
use cgp::extra::monad::providers::PipeMonadic;
use cgp::extra::monad::traits::MonadLayer;
use cgp::prelude::*;

impl<T> MonadLayer<Option<T>> for OptionMonadic {
    type Value = T;

    fn lift(value: T) -> Option<T> {
        Some(value)
    }
}

#[cgp_computer]
pub fn first_word(text: String) -> Option<Result<String, String>> {
    text.split_whitespace().next().map(|word| Ok(word.to_owned()))
}

#[cgp_computer]
pub fn parse_number(word: String) -> Option<Result<f64, String>> {
    Some(word.parse().map_err(|_| word))
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeMonadic<AndThenMonadicTrans<OptionMonadic>, Product![FirstWord, ParseNumber]>,
    }
}

pub fn leading_number(text: &str) -> Option<Result<f64, String>> {
    App.compute(PhantomData::<()>, text.to_owned())
}
```

The chain stops at a `None`, and at a `Some(Err(_))`. In the second case, the [step](./and_then.md)
holds only the `Err(_)`, and the chain has to return an `Option`. `lift` puts the `Some` back around
it.

## Forms

```rust
pub trait MonadLayer<Output> {
    type Value;

    fn lift(value: Self::Value) -> Output;
}
```

`Self` is the marker, and `Output` is the output of a step. The markers of CGP implement it in this
way:

| The marker | `Output` | `Value` | `lift(value)` |
| --- | --- | --- | --- |
| `IdentMonadic` | `T` | `T` | `value` |
| `AndThenMonadic` | `Result<T, E>` | `T` | `Ok(value)` |
| `OrElseMonadic` | `Result<T, E>` | `E` | `Err(value)` |

`AndThenMonadicTrans<M>` and `OrElseMonadicTrans<M>` do this for the value of `M`, and then use `M`
to make the whole output.

Source:
[`layer.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-monad/src/traits/layer.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
