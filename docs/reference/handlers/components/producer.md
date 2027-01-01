---
title: 'Producer — a value without an input'
description: 'The CGP component for a value that needs no input, such as a setting of the context, and how to put such a value at the start of a chain.'
sidebar_label: 'Producer'
sidebar_position: 4
slug: /reference/components/handler/producer
---

# `Producer`

`Producer` is the [handler component](./index.md) of [Context-Generic Programming (CGP)](/docs/) for
a step without an input. It often reads a value from the context, to start a chain:

```rust
use cgp::extra::handler::{
    CanCompute, ComputerComponent, PipeHandlers, Producer, ProducerComponent, PromoteProducer,
};
use cgp::prelude::*;

#[cgp_impl(new StationName)]
impl<Code> Producer<Code> {
    type Output = String;

    fn produce(&self, _code: PhantomData<Code>, #[implicit] name: &str) -> String {
        name.to_owned()
    }
}

#[cgp_computer]
pub fn title(name: String) -> String {
    format!("Weather at {name}")
}

#[derive(HasField)]
pub struct Station {
    pub name: String,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.extra.handler.ProducerComponent: StationName,
        @cgp.extra.handler.ComputerComponent:
            PipeHandlers<Product![PromoteProducer<StationName>, Title]>,
    }
}

pub fn heading(station: &Station) -> String {
    station.compute(PhantomData::<()>, ())
}
```

The chain is a [`Computer`](./computer.md), which has an input.
[`PromoteProducer`](../combinators/promote_producer.md) accepts any input there and ignores it. The
first entry is for a direct call, `station.produce(PhantomData::<()>)`.

A constant needs no provider of your own. [`#[cgp_producer]`](./cgp_producer.md) makes one from a
function, and its name can stand in a chain as it is.

## Forms

```rust
#[cgp_component(Producer)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
pub trait CanProduce<Code> {
    type Output;

    fn produce(&self, _code: PhantomData<Code>) -> Self::Output;
}
```

Import `CanProduce`, `Producer`, and the key `ProducerComponent` from `cgp::extra::handler`.

The component has no fallible and no async form. For a value that can fail, return a `Result` and
use [`PromoteTryProducer`](../combinators/promote_try_producer.md) in the chain, whose later steps
then run only after an `Ok`. For a value that has to be awaited, write a [`Handler`](./handler.md)
with the input `()`.

Source:
[`produce.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/produce.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
