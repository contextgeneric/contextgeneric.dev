---
title: 'PromoteProducer — a value as a step'
description: 'The CGP bundle that puts a value from a Producer where a step with an input is needed, such as at the start of a chain, and ignores the input.'
sidebar_label: 'PromoteProducer'
sidebar_position: 10
slug: /reference/providers/handler/promote_producer
---

# `PromoteProducer`

`PromoteProducer` lets a [`Producer`](../components/producer.md), which has no input, stand where a
step with an input is needed. The input is ignored. It is a bundle among the
[combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::handler::{
    CanCompute, ComputerComponent, PipeHandlers, Producer, ProducerComponent, PromoteProducer,
};
use cgp::prelude::*;

#[cgp_impl(new Altitude)]
impl<Code> Producer<Code> {
    type Output = f64;

    fn produce(&self, _code: PhantomData<Code>, #[implicit] altitude: f64) -> f64 {
        altitude
    }
}

#[cgp_computer]
pub fn show_feet(metres: f64) -> String {
    format!("{:.0} ft", metres * 3.28084)
}

#[derive(HasField)]
pub struct Station {
    pub altitude: f64,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeHandlers<Product![PromoteProducer<Altitude>, ShowFeet]>,
    }
}

pub fn altitude(station: &Station) -> String {
    station.compute(PhantomData::<()>, ())
}
```

A function with [`#[cgp_producer]`](../components/cgp_producer.md) has the bundle built in, and
stands in a chain by its own name.

## Forms

The bundle is a table, with an entry for every component with an input:

```rust
delegate_components! {
    <Provider>
    new PromoteProducer<Provider> {
        ComputerComponent: Promote<Provider>,
        [
            ComputerRefComponent,
            TryComputerComponent,
            TryComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
            HandlerComponent,
            HandlerRefComponent,
        ] ->
            PromoteComputer<Promote<Provider>>,
    }
}
```

- **The input can have any type,** also a borrowed one.
- **The entry for `ProducerComponent`** takes the producer itself.
- **A producer that returns a `Result`** needs
  [`PromoteTryProducer`](./promote_try_producer.md). Here the `Result` would be an ordinary value,
  and a chain would go on after an `Err`.

Source:
[`promote_all.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote_all.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
