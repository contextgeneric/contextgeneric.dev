---
title: 'PromoteComputer — a Computer as every kind'
description: 'The CGP bundle that offers a step which always succeeds as a fallible, an async, or a borrowing one, for a Computer that you wrote by hand.'
sidebar_label: 'PromoteComputer'
sidebar_position: 8
slug: /reference/providers/handler/promote_computer
---

# `PromoteComputer`

`PromoteComputer` offers a [`Computer`](../components/computer.md) as the other kinds of
[handler](../index.md). It is a bundle among the [combinators](./index.md) of [Context-Generic
Programming (CGP)](/docs/).

```rust
use cgp::extra::handler::{
    Computer, ComputerComponent, HandlerComponent, PromoteComputer, TryComputerComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new Calibrate)]
impl<Code> Computer<Code, f64> {
    type Output = f64;

    fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
        celsius + offset
    }
}

#[derive(HasField)]
pub struct Station {
    pub offset: f64,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.ComputerComponent: Calibrate,
        @cgp.extra.handler.[TryComputerComponent, HandlerComponent]: PromoteComputer<Calibrate>,
    }
}
```

A `Station` now has `compute`, `try_compute`, and `handle`, and all three run `Calibrate`. In a
chain, [`PromoteComputer<Calibrate>`](./index.md#example) is a step.

A function with [`#[cgp_computer]`](../components/cgp_computer.md) has the bundle built in.

## Forms

The bundle is a table, with an entry for each component with an input, apart from
`ComputerComponent`:

```rust
delegate_components! {
    <Provider>
    new PromoteComputer<Provider> {
        ComputerRefComponent: PromoteRef<Provider>,
        TryComputerComponent: Promote<Provider>,
        TryComputerRefComponent: PromoteRef<Promote<Provider>>,
        AsyncComputerComponent: PromoteAsync<Provider>,
        AsyncComputerRefComponent: PromoteRef<PromoteAsync<Provider>>,
        HandlerComponent: PromoteAsync<Promote<Provider>>,
        HandlerRefComponent: PromoteRef<PromoteAsync<Promote<Provider>>>,
    }
}
```

- **The entry for `ComputerComponent`** takes the step itself. With the bundle there, a check
  reports ``missing entry for `ComputerComponent` in provider `PromoteComputer<Calibrate>` ``.
- **The four entries for a borrowed input** need a step
  [that accepts a reference](../components/computer_ref.md#from-a-computer).
- **The entries for a fallible component** need an
  [error type](../../error-handling/has_error_type.md) on the context, and always return `Ok`. For
  a step that returns a `Result`, use [`PromoteTryComputer`](./promote_try_computer.md).

To use your provider without naming the bundle each time, give the provider a table of its own, as
`#[cgp_computer]` does:

```rust
delegate_components! {
    Calibrate {
        [TryComputerComponent, HandlerComponent]: PromoteComputer<Calibrate>,
    }
}
```

Source:
[`promote_all.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote_all.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
