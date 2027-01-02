---
title: 'PromoteTryComputer — from a returned Result'
description: 'The CGP bundle that offers a synchronous step which returns a Result as the other kinds of handler, with an Err as the failure of the fallible ones.'
sidebar_label: 'PromoteTryComputer'
sidebar_position: 9
slug: /reference/providers/handler/promote_try_computer
---

# `PromoteTryComputer`

`PromoteTryComputer` offers a [`Computer`](../components/computer.md) that returns a `Result` as the
other kinds of [handler](../index.md). In those that can fail, an `Err` is the failure. It is a
bundle among the [combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::handler::{
    CanCompute, CanTryCompute, Computer, ComputerComponent, PromoteTryComputer,
    TryComputerComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new CheckRange)]
#[handle_error]
impl<Code> Computer<Code, f64> {
    type Output = Result<f64, Error>;

    fn compute(
        &self,
        _code: PhantomData<Code>,
        celsius: f64,
        #[implicit] highest: f64,
    ) -> Result<f64, Error> {
        if celsius > highest {
            return Err(raise_error!("{celsius}° is above {highest}°"));
        }

        Ok(celsius)
    }
}

#[derive(HasField)]
pub struct Station {
    pub highest: f64,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.ComputerComponent: CheckRange,
        @cgp.extra.handler.TryComputerComponent: PromoteTryComputer<CheckRange>,
    }
}
```

`compute` returns the `Result` as its output, and `try_compute` returns it as success or failure.

Only a step that needs both is worth writing in this form. For a step that can fail,
[`TryComputer`](../components/try_computer.md) is the direct way. A function with
[`#[cgp_computer]`](../components/cgp_computer.md#fallible-functions) that returns a `Result` has
the bundle built in.

## Forms

The bundle is a table:

```rust
delegate_components! {
    <Provider>
    new PromoteTryComputer<Provider> {
        TryComputerComponent: TryPromote<Provider>,
        TryComputerRefComponent: PromoteRef<TryPromote<Provider>>,
        HandlerComponent: PromoteAsync<TryPromote<Provider>>,
        HandlerRefComponent: PromoteRef<PromoteAsync<TryPromote<Provider>>>,
        [
            ComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
        ] ->
            PromoteComputer<Provider>,
    }
}
```

- **The last three** cannot fail, so they return the `Result` as their output. They are the entries
  of [`PromoteComputer`](./promote_computer.md).
- **The error of the `Result`** has to be the
  [error type of the context](../../error-handling/has_error_type.md), for the components that can
  fail.
- **The entry for `ComputerComponent`** takes the step itself, and a borrowed input needs a step
  [that accepts a reference](../components/computer_ref.md#from-a-computer).

With `PromoteComputer` in its place, the table compiles too. `try_compute` then returns
`Ok(Err(..))` for a value out of range.

Source:
[`promote_all.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote_all.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
