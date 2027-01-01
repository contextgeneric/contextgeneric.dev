---
title: 'MatchWithValueHandlers — one handler for all'
description: 'The CGP provider that gives the payload of every variant to one handler, its forms for a borrowed enum, and why UseDispatch comes first.'
sidebar_label: 'MatchWithValueHandlers'
sidebar_position: 3
slug: /reference/providers/dispatch/match_with_value_handlers
---

# `MatchWithValueHandlers`

`MatchWithValueHandlers` matches an enum, and gives the payload of each variant to one handler. It
is one of the [dispatch combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

For an enum by value, prefer [`UseDispatch`](../../enum-dispatch/use_dispatch.md), which does the
same and also serves the components that can fail. This page has [the forms for a
reference](#a-reference-as-the-input), which `UseDispatch` leaves out.

```rust
use core::fmt::Display;

use cgp::extra::dispatch::MatchWithValueHandlers;
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
    DewPoint(f64),
    Humidity(u8),
}

#[cgp_computer]
pub fn show<Value: Display>(value: Value) -> String {
    value.to_string()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithValueHandlers<Show>,
    }
}
```

`App.compute(PhantomData::<()>, Reading::Humidity(40))` returns `40`.

## Forms

```rust
pub type MatchWithValueHandlers<Provider = UseContext> =
    UseInputDelegate<MatchWithFieldHandlersInputs<HandleFieldValue<Provider>>>;
```

`Provider` handles each type of payload. Without it, the payload goes back to the
[context](../../wiring/use_context.md), whose table then needs [an entry for each
type](../components/index.md#several-computations) beside the one for the enum.

The alias makes the list for a [`MatchWithHandlers`](./match_with_handlers.md) from the variants of
the enum, and its parts can appear in an error.

### A reference as the input

Here the input of the `Computer` is a `&mut Reading`, and the handler changes the payload in its
place:

```rust
use core::ops::AddAssign;

use cgp::extra::dispatch::MatchWithValueHandlersMut;
use cgp::extra::handler::{CanCompute, ComputerComponent};

#[cgp_computer]
pub fn double<Value: AddAssign + Copy>(value: &mut Value) {
    let copy = *value;
    *value += copy;
}

pub struct Doubler;

delegate_components! {
    Doubler {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithValueHandlersMut<Double>,
    }
}

pub fn double_reading(reading: &mut Reading) {
    Doubler.compute(PhantomData::<()>, reading)
}
```

The two forms for a reference serve these components:

| The form | It serves |
| --- | --- |
| `MatchWithValueHandlersMut<P>` | `Computer` and `AsyncComputer` with the input `&mut Reading` |
| `MatchWithValueHandlersRef<P>` | The same with the input `&Reading`, and [`ComputerRef`](../components/computer_ref.md) and [`AsyncComputerRef`](../components/async_computer_ref.md) |

For `ComputerRef`, `UseDispatch` works as well. The difference is in an enum that borrows, such as
`Token<'a>` with a variant `Word(&'a str)`. Through `ComputerRef`, both handle it only when the text
is `'static`, and the call fails with `borrowed data escapes outside of function` (`E0521`)
otherwise. `MatchWithValueHandlersRef` in the entry of `Computer` takes a `&Token<'a>` of any
lifetime.

## Errors

**A struct as the input.** The matchers are for enums. For a struct, the error names a private
trait:

```text
the trait bound `Struct! { width: f64 }: dispatch::providers::matchers::to_field_handlers::ToFieldHandlers<
```

To run one handler for each field of a struct, see the [maps over
fields](../../extensible-data/maps/index.md).

Source:
[`match_with_field_handlers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/matchers/match_with_field_handlers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
