---
title: 'BuildAndSetField — one field of a struct'
description: 'The CGP provider that computes one field for the list of BuildWithHandlers, also from the fields that earlier steps have set.'
sidebar_label: 'BuildAndSetField'
sidebar_position: 9
slug: /reference/providers/dispatch/build_and_set_field
---

# `BuildAndSetField`

`BuildAndSetField` is the step that computes one field in the list of a
[`BuildWithHandlers`](./build_with_handlers.md). It belongs to the [dispatch
combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::dispatch::{BuildAndSetField, BuildWithHandlers};
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Settings {
    pub sensor: String,
    pub width: usize,
}

#[cgp_producer]
pub fn roof() -> String {
    "/dev/roof".to_owned()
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
            BuildAndSetField<Symbol!("sensor"), Roof>,
            BuildAndSetField<Symbol!("width"), Narrow>,
        ]>,
    }
}

pub fn settings() -> Settings {
    RoofStation.compute(PhantomData::<()>, ())
}
```

## Forms

```rust
pub struct BuildAndSetField<Tag, Provider = UseContext>(pub PhantomData<(Tag, Provider)>);
```

- **`Tag`** is the [`Symbol!`](../../type-level/symbol.md) with the name of the field.
- **`Provider`** returns the value, in exactly the type of the field. Its input is a reference to
  the unfinished struct. A producer ignores it, as above. For one that you wrote yourself, such as
  to read a field of the context, use [`PromoteProducer<P>`](../combinators/promote_producer.md).

The step is a [`Computer`](../components/computer.md), a
[`TryComputer`](../components/try_computer.md), or a [`Handler`](../components/handler.md), as its
provider is.

### A field from another

A provider can read what the steps before it have set. It names the field in a bound on
[`HasField`](../../fields/has_field.md):

```rust
use cgp::core::field::traits::HasField;

#[cgp_computer]
pub fn width_of_name<Partial>(partial: &Partial) -> usize
where
    Partial: HasField<Symbol!("sensor"), Value = String>,
{
    partial.get_field(PhantomData).len()
}
```

`BuildAndSetField<Symbol!("width"), WidthOfName>` works after the step for `sensor`. Before it,
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) reports ``field `sensor` of `Settings` is not
set``. With many such steps, [builder
functions](../../extensible-data/builder-functions/index.md) are easier to read.

Source:
[`build_and_set_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/field_builders/build_and_set_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
