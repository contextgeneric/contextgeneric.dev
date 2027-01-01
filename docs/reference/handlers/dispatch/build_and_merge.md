---
title: 'BuildAndMerge — the fields of a part'
description: 'The CGP provider that builds a smaller struct and moves all its fields into a larger one, for the list of BuildWithHandlers.'
sidebar_label: 'BuildAndMerge'
sidebar_position: 10
slug: /reference/providers/dispatch/build_and_merge
---

# `BuildAndMerge`

`BuildAndMerge` is the step that adds all fields of a smaller struct in the list of a
[`BuildWithHandlers`](./build_with_handlers.md). It belongs to the [dispatch
combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::dispatch::{BuildAndMerge, BuildAndSetField, BuildWithHandlers};
use cgp::extra::handler::{
    CanCompute, ComputerComponent, Producer, ProducerComponent, PromoteProducer,
};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Settings {
    pub sensor: String,
    pub offset: f64,
    pub width: usize,
}

#[derive(CgpData)]
pub struct SensorPart {
    pub sensor: String,
    pub offset: f64,
}

#[cgp_impl(new ConfiguredSensor)]
impl<Code> Producer<Code> {
    type Output = SensorPart;

    fn produce(&self, _code: PhantomData<Code>, #[implicit] sensor_path: &str) -> SensorPart {
        SensorPart {
            sensor: sensor_path.to_owned(),
            offset: 0.0,
        }
    }
}

#[cgp_producer]
pub fn narrow() -> usize {
    20
}

#[derive(HasField)]
pub struct Station {
    pub sensor_path: String,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: BuildWithHandlers<Settings, Product![
            BuildAndMerge<PromoteProducer<ConfiguredSensor>>,
            BuildAndSetField<Symbol!("width"), Narrow>,
        ]>,
    }
}

pub fn settings(station: &Station) -> Settings {
    station.compute(PhantomData::<()>, ())
}
```

`ConfiguredSensor` reads the [context](/docs/reference/glossary#context), and does not depend on
`Settings`.

## Forms

```rust
pub struct BuildAndMerge<Provider = UseContext>(pub PhantomData<Provider>);
```

`Provider` returns the smaller struct. Each field of that struct has to be a field of the larger
one, with the same name and type, that no step has set yet. The step moves them with
[`CanBuildFrom`](../../extensible-data/casts/can_build_from.md), for which the smaller struct
derives [`CgpData`](../../extensible-data/shapes/derive_cgp_data.md).

The input of the provider is a reference to the unfinished struct, [as for
`BuildAndSetField`](./build_and_set_field.md#a-field-from-another). The step is a
[`Computer`](../components/computer.md), a [`TryComputer`](../components/try_computer.md), or a
[`Handler`](../components/handler.md), as its provider is.

Source:
[`build_and_merge.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/field_builders/build_and_merge.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
