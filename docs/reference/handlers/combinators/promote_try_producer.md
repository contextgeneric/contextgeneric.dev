---
title: 'PromoteTryProducer — a value or an error'
description: 'The CGP bundle for a Producer that returns a Result: a chain that starts with its value ends at an Err, and the later steps do not run.'
sidebar_label: 'PromoteTryProducer'
sidebar_position: 11
slug: /reference/providers/handler/promote_try_producer
---

# `PromoteTryProducer`

`PromoteTryProducer` puts a [`Producer`](../components/producer.md) that returns a `Result` at the
start of a chain, which ends there on an `Err`. It is a bundle among the [combinators](./index.md)
of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::handler::{
    CanTryCompute, PipeHandlers, Producer, ProducerComponent, PromoteTryProducer,
    TryComputerComponent,
};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_impl(new LastReading)]
#[handle_error]
impl<Code> Producer<Code> {
    type Output = Result<f64, Error>;

    fn produce(
        &self,
        _code: PhantomData<Code>,
        #[implicit] last: Option<f64>,
    ) -> Result<f64, Error> {
        last.ok_or_else(|| raise_error!("no reading yet"))
    }
}

#[cgp_computer]
pub fn show_degrees(degrees: f64) -> String {
    format!("{degrees:.1}°")
}

#[derive(HasField)]
pub struct Station {
    pub last: Option<f64>,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeHandlers<Product![PromoteTryProducer<LastReading>, ShowDegrees]>,
    }
}

pub fn display(station: &Station) -> Result<String, anyhow::Error> {
    station.try_compute(PhantomData::<()>, ())
}
```

A function with [`#[cgp_producer]`](../components/cgp_producer.md) that returns a `Result` has the
bundle built in.

## Forms

The bundle is a table, with an entry for every component with an input:

```rust
delegate_components! {
    <Provider>
    new PromoteTryProducer<Provider> {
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
            PromoteTryComputer<Promote<Provider>>,
    }
}
```

- **The components that can fail** return the `Err` as their failure. It has to have the
  [error type of the context](../../error-handling/has_error_type.md).
- **The others,** such as `Computer`, return the whole `Result` as their output.
- **The input** can have any type, and is ignored, as with
  [`PromoteProducer`](./promote_producer.md).

Source:
[`promote_all.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote_all.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
