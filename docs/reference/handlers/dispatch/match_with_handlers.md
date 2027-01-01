---
title: 'MatchWithHandlers — a handler per variant'
description: 'The CGP provider that matches an enum with a list of arms written by hand, so that two variants with one payload type can have different handlers.'
sidebar_label: 'MatchWithHandlers'
sidebar_position: 1
slug: /reference/providers/dispatch/match_with_handlers
---

# `MatchWithHandlers`

`MatchWithHandlers` matches an enum with a list that names a handler for each variant. It is one of
the [dispatch combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::dispatch::{ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers};
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
    DewPoint(f64),
    Humidity(u8),
}

#[cgp_computer]
pub fn show_temperature(celsius: f64) -> String {
    format!("{celsius:.1}°")
}

#[cgp_computer]
pub fn show_dew_point(celsius: f64) -> String {
    format!("dew at {celsius:.1}°")
}

#[cgp_computer]
pub fn show_humidity(percent: u8) -> String {
    format!("{percent} %")
}

pub type On<Name, Handler> = ExtractFieldAndHandle<Name, HandleFieldValue<Handler>>;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithHandlers<Product![
            On<Symbol!("Temperature"), ShowTemperature>,
            On<Symbol!("DewPoint"), ShowDewPoint>,
            On<Symbol!("Humidity"), ShowHumidity>,
        ]>,
    }
}

pub fn show(reading: Reading) -> String {
    App.compute(PhantomData::<()>, reading)
}
```

`On` is an alias of this example. An arm is an
[`ExtractFieldAndHandle`](./extract_field_and_handle.md), which finds the variant, with a
[`HandleFieldValue`](./handle_field_value.md) in it, which takes the payload out.

With [`UseDispatch`](../../enum-dispatch/use_dispatch.md), `Temperature` and `DewPoint` would have
the same handler, since the type of the payload decides there.

## Forms

```rust
pub struct MatchWithHandlers<Handlers>(pub PhantomData<Handlers>);
```

`Handlers` is a [`Product!`](../../type-level/product.md) list of arms. It has exactly one arm for
each variant, in any order, and all of them return the same type. An arm can be a
[`DowncastAndHandle`](./downcast_and_handle.md), which takes several variants at once.

### A borrowed enum

Two more matchers take a reference as the input, and leave the enum with the caller:

| The matcher | The input | Each handler gets |
| --- | --- | --- |
| `MatchWithHandlersRef<Handlers>` | `&Reading` | `&f64` or `&u8` |
| `MatchWithHandlersMut<Handlers>` | `&mut Reading` | `&mut f64` or `&mut u8` |

They stand in the entry of `ComputerComponent` too. For
[`ComputerRefComponent`](../components/computer_ref.md), write
`PromoteRef<MatchWithHandlersRef<..>>`.

### Handlers that can fail

When the handlers return a `Result` with the
[error type of the context](../../error-handling/has_error_type.md), put
[`PromoteTryComputer`](../combinators/promote_try_computer.md) around the matcher. It then serves
`TryComputer` and `Handler`, and an `Err` is the failure. Around handlers that always succeed, put
[`PromoteComputer`](../combinators/promote_computer.md).

## How the list runs

The matcher turns the enum into its [extractor](../../extensible-data/extraction/index.md), and runs
the arms as a list of attempts:

```rust
pub type DispatchMatchers<Providers> = PipeMonadic<OrElseMonadic, Providers>;
```

An arm returns `Ok` with the output for its own variant, and otherwise `Err` with the rest.
[`PipeMonadic`](../monads/pipe_monadic.md) with `OrElseMonadic` stops at the first `Ok`. These names
appear in errors, as in the one below.

## Errors

**Arms with different outputs.** If `show_humidity` returned a `u8`, the error would not name the
two types. It starts like this, and goes on with the whole list:

```text
the provider trait `Computer<(), Result<String, __PartialReading<IsVoid, IsPresent, IsPresent>>>` with context `App` is not implemented for provider `OrElse<IdentMonadic, ComposeHandlers<
```

Compare the return types of the handlers. The errors for a wrong list are [on the page of the
group](./index.md#rules-for-the-group).

Source:
[`match_with_handlers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/with_handlers/match_with_handlers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
