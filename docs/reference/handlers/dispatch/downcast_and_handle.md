---
title: 'DowncastAndHandle — several variants at once'
description: 'The CGP provider that gives a group of variants to one handler, as a smaller enum, for the list of MatchWithHandlers.'
sidebar_label: 'DowncastAndHandle'
sidebar_position: 7
slug: /reference/providers/dispatch/downcast_and_handle
---

# `DowncastAndHandle`

`DowncastAndHandle` is an arm for several variants at once in the list of a
[`MatchWithHandlers`](./match_with_handlers.md). Its handler gets them as a smaller enum. It belongs
to the [dispatch combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::dispatch::{
    DowncastAndHandle, ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers,
};
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Message {
    Temperature(f64),
    Storm(String),
    Frost,
}

#[derive(CgpData)]
pub enum Alarm {
    Storm(String),
    Frost,
}

#[cgp_computer]
pub fn show_temperature(celsius: f64) -> String {
    format!("{celsius:.1}°")
}

#[cgp_computer]
pub fn show_alarm(alarm: Alarm) -> String {
    match alarm {
        Alarm::Storm(name) => format!("storm {name}"),
        Alarm::Frost => "frost".to_owned(),
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithHandlers<Product![
            ExtractFieldAndHandle<Symbol!("Temperature"), HandleFieldValue<ShowTemperature>>,
            DowncastAndHandle<Alarm, ShowAlarm>,
        ]>,
    }
}
```

After the arm, neither `Storm` nor `Frost` is left, so the list is complete. `show_alarm` does not
depend on `Message`.

## Forms

```rust
pub struct DowncastAndHandle<Input, Provider = UseContext>(pub PhantomData<(Input, Provider)>);
```

`Input` is the smaller enum, here `Alarm`. Each of its variants has the name and the payload type of
a variant of the larger one, as for every [downcast](../../extensible-data/casts/index.md). Without
a `Provider`, the smaller enum goes back to the [context](../../wiring/use_context.md).

The arm serves [`Computer`](../components/computer.md) and
[`AsyncComputer`](../components/async_computer.md), for an enum by value. It does not work in
`MatchWithHandlersRef`, where the payloads are references, and has no form for
[`MatchFirstWithHandlers`](./match_first_with_handlers.md).

Source:
[`extract_handle.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/field_matchers/extract_handle.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
