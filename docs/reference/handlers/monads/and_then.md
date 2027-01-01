---
title: 'AndThen — a step for the Ok case'
description: 'The CGP provider that runs a step on the value of an Ok and passes an Err on, in an ordinary chain of PipeHandlers.'
sidebar_label: 'AndThen'
sidebar_position: 2
slug: /reference/providers/monad/and_then
---

# `AndThen`

`AndThen` runs a step on the value of an `Ok`, and passes an `Err` on without running it. It is the
step that [`PipeMonadic`](./pipe_monadic.md) puts between two others for `AndThenMonadic`, among the
[monads](./index.md) of [Context-Generic Programming (CGP)](/docs/). In a
[`PipeHandlers`](../combinators/pipe_handlers.md) list, you can write it yourself:

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
use cgp::extra::monad::monadic::and_then::AndThen;
use cgp::extra::monad::monadic::ident::IdentMonadic;
use cgp::prelude::*;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, String> {
    text.parse().map_err(|_| text)
}

#[cgp_computer]
pub fn check_range(celsius: f64) -> Result<f64, String> {
    if celsius > 60.0 { Err(format!("{celsius}")) } else { Ok(celsius) }
}

#[cgp_computer]
pub fn show_result(result: Result<f64, String>) -> String {
    match result {
        Ok(celsius) => format!("{celsius:.1}°"),
        Err(text) => format!("not usable: {text}"),
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeHandlers<Product![ParseCelsius, AndThen<IdentMonadic, CheckRange>, ShowResult]>,
    }
}

pub fn display(text: &str) -> String {
    App.compute(PhantomData::<()>, text.to_owned())
}
```

`CheckRange` runs only for a number. `ShowResult` is an ordinary step, and gets the `Result` in both
cases.

## Forms

```rust
pub struct AndThen<M, Cont>(pub PhantomData<(M, Cont)>);
```

- **`Cont`** is the step. It returns a `Result` with the same error type as the input.
- **`M`** is the marker for a `Result` around the output of `Cont`, and `IdentMonadic` when there is
  none. [`MonadLayer`](./monad_layer.md) says what it does.

It serves [`Computer`](../components/computer.md) and
[`AsyncComputer`](../components/async_computer.md). [`OrElse`](./or_else.md) is the same for the
other case.

Source:
[`and_then.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-monad/src/monadic/and_then.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
