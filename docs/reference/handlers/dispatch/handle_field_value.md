---
title: 'HandleFieldValue — the payload alone'
description: 'The CGP provider that takes the payload out of its Field in an arm of a match, so that an ordinary handler of the payload type can serve.'
sidebar_label: 'HandleFieldValue'
sidebar_position: 6
slug: /reference/providers/dispatch/handle_field_value
---

# `HandleFieldValue`

`HandleFieldValue` stands between an arm of a match and a handler that wants the payload alone. It
belongs to the [dispatch combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::core::field::traits::StaticString;
use cgp::core::field::types::Field;
use cgp::extra::dispatch::{ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers};
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
    Humidity(u8),
}

#[cgp_computer]
pub fn show_temperature(celsius: f64) -> String {
    format!("{celsius:.1}°")
}

#[cgp_computer]
pub fn show_with_name<Name: StaticString>(reading: Field<Name, u8>) -> String {
    format!("{} {} %", Name::VALUE, reading.value)
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithHandlers<Product![
            ExtractFieldAndHandle<Symbol!("Temperature"), HandleFieldValue<ShowTemperature>>,
            ExtractFieldAndHandle<Symbol!("Humidity"), ShowWithName>,
        ]>,
    }
}
```

An [`ExtractFieldAndHandle`](./extract_field_and_handle.md) gives its handler a
[`Field`](../../type-level/field.md), which is the payload with the name of its variant.
`ShowWithName` takes it. `ShowTemperature` takes an `f64`, and so needs `HandleFieldValue`.

## Forms

```rust
pub struct HandleFieldValue<Provider = UseContext>(pub PhantomData<Provider>);
```

Without a `Provider`, the payload goes back to the [context](../../wiring/use_context.md), whose
table needs an entry for its type. It serves [`Computer`](../components/computer.md) and
[`AsyncComputer`](../components/async_computer.md).

`HandleFirstFieldValue<Provider>` does the same in an arm of
[`MatchFirstWithHandlers`](./match_first_with_handlers.md). Its handler gets the pair of the payload
and the other value.

## Errors

**A missing `HandleFieldValue`** shows as an input of the wrong type:

```text
`ShowTemperature` implements `Computer` only with `Input = f64`, not `Input = Field<Symbol!("Temperature"), f64>`
```

Source:
[`field_value.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/field_matchers/field_value.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
