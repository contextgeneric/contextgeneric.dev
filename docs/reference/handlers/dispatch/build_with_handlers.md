---
title: 'BuildWithHandlers — a struct from a list'
description: 'The CGP provider that builds a struct with a list of steps from the wiring, each of which adds one field or the fields of a part.'
sidebar_label: 'BuildWithHandlers'
sidebar_position: 8
slug: /reference/providers/dispatch/build_with_handlers
---

# `BuildWithHandlers`

`BuildWithHandlers` builds a struct with a list of steps, and each step adds some of its fields. It
is one of the [dispatch combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::dispatch::{BuildAndMerge, BuildAndSetField, BuildWithHandlers};
use cgp::extra::handler::{CanCompute, ComputerComponent};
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

#[cgp_producer]
pub fn roof_sensor() -> SensorPart {
    SensorPart {
        sensor: "/dev/roof".to_owned(),
        offset: 0.5,
    }
}

#[cgp_producer]
pub fn narrow() -> usize {
    20
}

pub struct RoofStation;

delegate_components! {
    RoofStation {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: BuildWithHandlers<Settings, Product![
            BuildAndMerge<RoofSensor>,
            BuildAndSetField<Symbol!("width"), Narrow>,
        ]>,
    }
}

pub fn settings() -> Settings {
    RoofStation.compute(PhantomData::<()>, ())
}
```

[`BuildAndMerge`](./build_and_merge.md) adds the two fields of the `SensorPart`, and
[`BuildAndSetField`](./build_and_set_field.md) the `width`. When every step is a `BuildAndMerge`,
[`BuildAndMergeOutputs`](./build_and_merge_outputs.md) is shorter.

## Forms

```rust
pub struct BuildWithHandlers<Output, Handlers>(pub PhantomData<(Output, Handlers)>);
```

- **`Output`** is the struct.
  [`#[derive(BuildField)]`](../../extensible-data/shapes/derive_build_field.md) is enough for it,
  and is part of `CgpData`.
- **`Handlers`** is a [`Product!`](../../type-level/product.md) list of steps. Together they set
  each field once. They run in the order of the list, so a step [can read the
  fields](./build_and_set_field.md#a-field-from-another) that the steps before it have set.

The steps decide the kind of the builder. It is a [`Computer`](../components/computer.md), a
[`TryComputer`](../components/try_computer.md), or a [`Handler`](../components/handler.md), and the
two that can fail stop at the first error. The input is ignored.

Source:
[`build_with_handlers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/with_handlers/build_with_handlers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
