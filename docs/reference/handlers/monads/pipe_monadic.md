---
title: 'PipeMonadic — a chain that can stop early'
description: 'The CGP provider that runs a list of steps until an Ok or an Err, for each handler component: nested results, and attempts with the error of the context.'
sidebar_label: 'PipeMonadic'
sidebar_position: 1
slug: /reference/providers/monad/pipe_monadic
---

# `PipeMonadic`

`PipeMonadic` runs a list of steps, and a marker says which outputs end it. It is the provider of
the [monads](./index.md) in [Context-Generic Programming (CGP)](/docs/). This chain stops at the
first `Err`:

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::extra::monad::monadic::and_then::AndThenMonadic;
use cgp::extra::monad::providers::PipeMonadic;
use cgp::prelude::*;

#[derive(Debug, PartialEq)]
pub enum Fault {
    TooHot,
    TooDry,
}

#[cgp_computer]
pub fn check_heat((celsius, percent): (f64, u8)) -> Result<(f64, u8), Fault> {
    if celsius > 60.0 { Err(Fault::TooHot) } else { Ok((celsius, percent)) }
}

#[cgp_computer]
pub fn check_air((celsius, percent): (f64, u8)) -> Result<f64, Fault> {
    if percent < 5 { Err(Fault::TooDry) } else { Ok(celsius) }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeMonadic<AndThenMonadic, Product![CheckHeat, CheckAir]>,
    }
}

pub fn check(celsius: f64, percent: u8) -> Result<f64, Fault> {
    App.compute(PhantomData::<()>, (celsius, percent))
}
```

`Fault` is an ordinary value here, and `App` has no error type.

## Forms

```rust
pub struct PipeMonadic<M, Providers>(pub PhantomData<(M, Providers)>);
```

- **`M`** is one of the [markers](./index.md#the-monad-markers), or [your own](./monadic_bind.md).
- **`Providers`** is a [`Product!`](../../type-level/product.md) list of steps. A list of one step
  is that step, and an empty one provides nothing.

### A `Result` inside a `Result`

Some steps return two results in one, such as a `Result<Result<T, E1>, E2>`. The markers with
`Trans` go on from one place in it:

| Marker | The output of a step | Goes on with |
| --- | --- | --- |
| `AndThenMonadicTrans<AndThenMonadic>` | `Result<Result<T, E1>, E2>` | The `T` of an `Ok(Ok(_))` |
| `OrElseMonadicTrans<AndThenMonadic>` | `Result<Result<T, E1>, E2>` | The `E1` of an `Ok(Err(_))` |
| `AndThenMonadicTrans<OrElseMonadic>` | `Result<T1, Result<T2, E>>` | The `T2` of an `Err(Ok(_))` |
| `OrElseMonadicTrans<OrElseMonadic>` | `Result<T1, Result<T2, E>>` | The `E` of an `Err(Err(_))` |

Every other value ends the chain. The marker in the brackets is for the outer `Result`. The markers
nest further in the same way.

### For a component that can fail

A [`TryComputer`](../components/try_computer.md) and a [`Handler`](../components/handler.md) already
have a `Result` around each output, with the error of the context. That error always ends the chain.
The marker is then for a second `Result` in the output:

```rust
use cgp::extra::handler::{CanTryCompute, TryComputerComponent};
use cgp::extra::monad::monadic::or_else::OrElseMonadic;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub fn read_cache(name: String) -> Result<Result<f64, String>, anyhow::Error> {
    anyhow::ensure!(!name.is_empty(), "the sensor has no name");

    Ok(if name == "roof" { Ok(21.5) } else { Err(name) })
}

#[cgp_computer]
pub fn read_default(name: String) -> Result<Result<f64, String>, anyhow::Error> {
    Ok(if name == "cellar" { Ok(12.0) } else { Err(name) })
}

pub struct Station;

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeMonadic<OrElseMonadic, Product![ReadCache, ReadDefault]>,
    }
}
```

`ReadDefault` runs when `ReadCache` returns `Ok(Err(name))`. When `ReadCache` fails, it does not.

The component therefore decides which provider serves a goal. Here `L` is the list:

| You want to | For `Computer`, `AsyncComputer` | For `TryComputer`, `Handler` |
| --- | --- | --- |
| Stop at the first error | `PipeMonadic<AndThenMonadic, L>` | [`PipeHandlers<L>`](../combinators/pipe_handlers.md) |
| Try until one step succeeds | `PipeMonadic<OrElseMonadic, L>` | The promoted chain below |
| Go on or stop by a `Result` inside the success | A marker with `Trans` | `PipeMonadic` with the plain marker |

### Attempts with the error of the context

To go on after an error of the context, chain the steps as a `Computer`, and put
[`PromoteTryComputer`](../combinators/promote_try_computer.md) around the chain:

```rust
use cgp::extra::handler::PromoteTryComputer;

#[cgp_computer]
pub fn read_sensor(path: String) -> Result<f64, anyhow::Error> {
    Ok(std::fs::read_to_string(path)?.trim().parse()?)
}

#[cgp_computer]
pub fn last_known(error: anyhow::Error) -> Result<f64, anyhow::Error> {
    eprintln!("the last known value is used: {error}");

    Ok(20.0)
}

pub struct Robust;

delegate_components! {
    Robust {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PromoteTryComputer<PipeMonadic<OrElseMonadic, Product![ReadSensor, LastKnown]>>,
    }
}
```

The second step gets the error of the first one as its input.

## Expansion

`PipeMonadic` is a table that forwards the component to a nest of other providers. For
`Product![A, B, C]` and `AndThenMonadic`, this is the nest:

```rust
ComposeHandlers<A, AndThen<IdentMonadic, ComposeHandlers<B, AndThen<IdentMonadic, C>>>>
```

For a component that can fail, the marker `TryPromoteProviders` puts each step into a
[`TryPromote`](../combinators/try_promote.md), and the whole nest is in one as well. You meet these
names in errors.

## Errors

**A plain marker where the component can fail.** With `AndThenMonadic` and steps that return a
`Result<T, anyhow::Error>`, a `Handler` expects a second `Result`, which the steps do not return:

```text
`AndThen<AndThenMonadic, TryPromote<ParseCelsius>>` implements `AsyncComputer` only with `Input = Result<_, _>`, not `Input = String`
```

Use `PipeHandlers` for such steps.

**A last step without a `Result`** fails with `E0271`, which expects a `Result<_, String>` where the
step returns a `String`, for example. To go on with a plain step after the chain, put the chain into
a `PipeHandlers` list. The step then gets the whole `Result`.

Source:
[`pipe_monadic.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-monad/src/providers/pipe_monadic.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
