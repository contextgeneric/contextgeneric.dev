---
title: 'MatchFirstWithHandlers — an enum in a pair'
description: 'The CGP provider that matches an enum whose handlers need one more value, as the input (Reading, usize), with its short forms for one handler.'
sidebar_label: 'MatchFirstWithHandlers'
sidebar_position: 2
slug: /reference/providers/dispatch/match_first_with_handlers
---

# `MatchFirstWithHandlers`

`MatchFirstWithHandlers` matches an enum that arrives in a pair, and gives the second value to each
handler. It is one of the [dispatch combinators](./index.md) of [Context-Generic Programming
(CGP)](/docs/).

```rust
use cgp::extra::dispatch::{
    ExtractFirstFieldAndHandle, HandleFirstFieldValue, MatchFirstWithHandlers,
};
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
    Humidity(u8),
}

#[cgp_computer]
pub fn show_temperature(celsius: f64, digits: usize) -> String {
    format!("{celsius:.digits$}°")
}

#[cgp_computer]
pub fn show_humidity(percent: u8, _digits: usize) -> String {
    format!("{percent} %")
}

pub type On<Name, Handler> = ExtractFirstFieldAndHandle<Name, HandleFirstFieldValue<Handler>>;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchFirstWithHandlers<Product![
            On<Symbol!("Temperature"), ShowTemperature>,
            On<Symbol!("Humidity"), ShowHumidity>,
        ]>,
    }
}

pub fn show(reading: Reading, digits: usize) -> String {
    App.compute(PhantomData::<()>, (reading, digits))
}
```

A function with [`#[cgp_computer]`](../components/cgp_computer.md#forms) and two parameters takes a
pair, so each handler gets its payload and the `digits`.

A [component of your own](../../components/index.md) can have the second value as an argument, as
`show(&self, #[dispatch] value: T, digits: usize)`, and then needs only
[`UseDispatch`](../../enum-dispatch/index.md).

## Forms

```rust
pub struct MatchFirstWithHandlers<Handlers>(pub PhantomData<Handlers>);
```

The list follows the rules of [`MatchWithHandlers`](./match_with_handlers.md#forms). Its arms are
`ExtractFirstFieldAndHandle` and `HandleFirstFieldValue`, which pass the second value along. For
several values, make the second one a tuple.

### One handler for every variant

These forms make the list from the enum, as
[`MatchWithValueHandlers`](./match_with_value_handlers.md) and
[`MatchWithFieldHandlers`](./match_with_field_handlers.md) do. `P` is the handler:

| The input | `P` gets the payload | `P` gets the payload with its name | A list by hand |
| --- | --- | --- | --- |
| `(Reading, T)` | `MatchFirstWithValueHandlers<P>` | `MatchFirstWithFieldHandlers<P>` | `MatchFirstWithHandlers` |
| `(&Reading, T)` | `MatchFirstWithValueHandlersRef<P>` | `MatchFirstWithFieldHandlersRef<P>` | `MatchFirstWithHandlersRef` |
| `(&mut Reading, T)` | `MatchFirstWithValueHandlersMut<P>` | `MatchFirstWithFieldHandlersMut<P>` | `MatchFirstWithHandlersMut` |

Without `P`, each pair goes back to the context, whose table has an entry for it:

```rust
use cgp::extra::dispatch::MatchFirstWithValueHandlers;

pub struct ByInput;

delegate_components! {
    ByInput {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent.<Code> Code.(f64, usize): ShowTemperature,
        @cgp.extra.handler.ComputerComponent.<Code> Code.(u8, usize): ShowHumidity,
        @cgp.extra.handler.ComputerComponent.<Code> Code.(Reading, usize):
            MatchFirstWithValueHandlers,
    }
}
```

Source:
[`match_first_with_handlers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/with_handlers/match_first_with_handlers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
