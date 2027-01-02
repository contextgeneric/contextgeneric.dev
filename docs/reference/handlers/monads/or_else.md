---
title: 'OrElse — a step for the Err case'
description: 'The CGP provider that runs a step on the value of an Err and passes an Ok on, as a fallback in an ordinary chain of PipeHandlers.'
sidebar_label: 'OrElse'
sidebar_position: 3
slug: /reference/providers/monad/or_else
---

# `OrElse`

`OrElse` runs a step on the value of an `Err`, and passes an `Ok` on without running it. It is the
step that [`PipeMonadic`](./pipe_monadic.md) puts between two others for `OrElseMonadic`, among the
[monads](./index.md) of [Context-Generic Programming (CGP)](/docs/). In a
[`PipeHandlers`](../combinators/pipe_handlers.md) list, you can write it yourself:

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
use cgp::extra::monad::monadic::ident::IdentMonadic;
use cgp::extra::monad::monadic::or_else::OrElse;
use cgp::prelude::*;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, String> {
    text.parse().map_err(|_| text)
}

#[cgp_computer]
pub fn read_word(text: String) -> Result<f64, String> {
    match text.as_str() {
        "freezing" => Ok(0.0),
        "boiling" => Ok(100.0),
        _ => Err(text),
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeHandlers<Product![ParseCelsius, OrElse<IdentMonadic, ReadWord>]>,
    }
}

pub fn parse(text: &str) -> Result<f64, String> {
    App.compute(PhantomData::<()>, text.to_owned())
}
```

`ReadWord` runs only for a text that is not a number.

## Forms

```rust
pub struct OrElse<M, Cont>(pub PhantomData<(M, Cont)>);
```

- **`Cont`** is the step. It returns a `Result` whose `Ok` has the same type as that of the input.
  Its error can have another type.
- **`M`** is the marker for a `Result` around the output of `Cont`, and `IdentMonadic` when there is
  none. [`MonadLayer`](./monad_layer.md) says what it does.

It serves [`Computer`](../components/computer.md) and
[`AsyncComputer`](../components/async_computer.md). [`AndThen`](./and_then.md) is the same for the
other case.

Source:
[`or_else.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-monad/src/monadic/or_else.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
