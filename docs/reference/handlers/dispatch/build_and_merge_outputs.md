---
title: 'BuildAndMergeOutputs — a struct from parts'
description: 'The CGP provider that joins smaller structs into a larger one, so that each application names the parts that it is built from in its wiring.'
sidebar_label: 'BuildAndMergeOutputs'
sidebar_position: 11
slug: /reference/providers/dispatch/build_and_merge_outputs
---

# `BuildAndMergeOutputs`

`BuildAndMergeOutputs` builds a struct from providers that each return a part of it. It is one of
the [dispatch combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/). Two stations
share the display here, and have different sensors:

```rust
use cgp::extra::dispatch::BuildAndMergeOutputs;
use cgp::extra::handler::{CanTryCompute, TryComputerComponent};
use cgp::prelude::*;
use cgp_error_anyhow::UseAnyhowError;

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

#[cgp_producer]
pub fn roof_sensor() -> SensorPart {
    SensorPart {
        sensor: "/dev/roof".to_owned(),
        offset: 0.5,
    }
}

#[cgp_producer]
pub fn found_sensor() -> Result<SensorPart, anyhow::Error> {
    anyhow::bail!("no sensor is connected")
}

#[derive(CgpData)]
pub struct DisplayPart {
    pub width: usize,
}

#[cgp_producer]
pub fn small_display() -> DisplayPart {
    DisplayPart { width: 20 }
}

pub struct RoofStation;

delegate_components! {
    RoofStation {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            BuildAndMergeOutputs<Settings, Product![RoofSensor, SmallDisplay]>,
    }
}

pub struct PortableStation;

delegate_components! {
    PortableStation {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            BuildAndMergeOutputs<Settings, Product![FoundSensor, SmallDisplay]>,
    }
}
```

`RoofStation.try_compute(PhantomData::<()>, ())` returns the `Settings`. The `PortableStation`
returns the error of its sensor.

## Forms

The provider is a table. It puts a [`BuildAndMerge`](./build_and_merge.md) around each provider in
the list, and runs the result as a [`BuildWithHandlers`](./build_with_handlers.md):

```rust
delegate_components! {
    <Output, Handlers: MapFields<ToBuildAndMergeHandler>>
    new BuildAndMergeOutputs<Output, Handlers> {
        [
            ComputerComponent,
            TryComputerComponent,
            HandlerComponent,
        ]:
            BuildWithHandlers<Output, Handlers::Mapped>
    }
}
```

- **The parts** together have each field of `Output` once, and no others. Each part derives
  [`CgpData`](../../extensible-data/shapes/derive_cgp_data.md).
- **For a single field,** use [`BuildAndSetField`](./build_and_set_field.md) in a
  `BuildWithHandlers`.
- **A provider that is async** works in the entry of [`Handler`](../components/handler.md). The
  parts are then built one after another.
- **Other components** have no entry here, such as `AsyncComputer` and those for a borrowed input.

Source:
[`build_and_merge_outputs.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/builders/build_and_merge_outputs.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
