---
title: 'Handle each variant, or build in parts'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The CGP providers that send each variant of an enum to a handler, or build a struct from independent parts, and when UseDispatch is enough.'
---

# Dispatch combinators

The dispatch combinators of [Context-Generic Programming (CGP)](/docs/) are
[handlers](../index.md) that send each variant of an enum to a handler of its own, or build a struct
from several parts. They are for the cases that [enum dispatch](../../enum-dispatch/index.md) and
[builder functions](../../extensible-data/builder-functions/index.md) leave out.

## Example

Two readings of a weather station are both an `f64`, so only the name of the variant tells them
apart. This function gets the name together with the value:

```rust
use core::fmt::Display;

use cgp::core::field::traits::StaticString;
use cgp::core::field::types::Field;
use cgp::extra::dispatch::MatchWithFieldHandlers;
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
    DewPoint(f64),
    Humidity(u8),
}

#[cgp_computer]
pub fn show_reading<Name: StaticString, Value: Display>(reading: Field<Name, Value>) -> String {
    format!("{}: {}", Name::VALUE, reading.value)
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithFieldHandlers<ShowReading>,
    }
}
```

`App.compute(PhantomData::<()>, Reading::DewPoint(11.5))` returns `DewPoint: 11.5`. `show_reading`
does not name the enum, and works for every other enum whose payloads can be displayed.

## How a matcher works

A **matcher** has a list with one arm for each variant. An arm tests whether the value is its
variant. If it is, the arm gives the payload to its handler, and the match ends. Otherwise, the next
arm gets the rest, which is a type without the variants tried so far. After the last arm, no variant
may be left. The compiler checks this, so a list that lacks a variant is an error.

`MatchWithFieldHandlers` makes the list from the enum. With
[`MatchWithHandlers`](./match_with_handlers.md), you write it yourself, and each variant can have
another handler.

## A struct from independent parts

The builders do the reverse. Each provider in the list returns a part of the struct, and an
application puts the parts together in its wiring:

```rust
use cgp::extra::dispatch::BuildAndMergeOutputs;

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

#[derive(CgpData)]
pub struct DisplayPart {
    pub width: usize,
}

#[cgp_producer]
pub fn roof_sensor() -> SensorPart {
    SensorPart {
        sensor: "/dev/roof".to_owned(),
        offset: 0.5,
    }
}

#[cgp_producer]
pub fn small_display() -> DisplayPart {
    DisplayPart { width: 20 }
}

pub struct RoofStation;

delegate_components! {
    RoofStation {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            BuildAndMergeOutputs<Settings, Product![RoofSensor, SmallDisplay]>,
    }
}
```

`RoofStation.compute(PhantomData::<()>, ())` returns the `Settings`. Another station lists other
parts. [Dispatching on enum variants](/docs/concepts/dispatching) explains the idea of the matchers,
and [Application builders](/docs/concepts/application-builders) that of the builders.

## When to use it

For an enum, start with [`UseDispatch`](../../enum-dispatch/use_dispatch.md). It serves every
handler component, also those that can fail. Use a matcher in these cases:

| The case | Use |
| --- | --- |
| A handler needs the name of the variant | [`MatchWithFieldHandlers`](./match_with_field_handlers.md) |
| Two variants with the same payload type need different handlers | [`MatchWithHandlers`](./match_with_handlers.md) |
| One handler takes several variants, as a smaller enum | [`DowncastAndHandle`](./downcast_and_handle.md) in such a list |
| The input is a pair of the enum and something else | [`MatchFirstWithHandlers`](./match_first_with_handlers.md) |
| The input of a `Computer` is a reference, as `&Reading` or `&mut Reading` | [`MatchWithValueHandlersRef` or `MatchWithValueHandlersMut`](./match_with_value_handlers.md#a-reference-as-the-input) |

For a struct, start with [`#[builder]`](../../extensible-data/builder-functions/index.md), whose
steps read the results of each other. Use a builder of this page when an application should choose
the parts in its wiring:

| The case | Use |
| --- | --- |
| Every provider returns a part as a struct | [`BuildAndMergeOutputs`](./build_and_merge_outputs.md) |
| Some providers return a single field | [`BuildWithHandlers`](./build_with_handlers.md) |

## Rules for the group

- **Imports:** every name comes from `cgp::extra::dispatch`.
- **The type derives [`CgpData`](../../extensible-data/shapes/derive_cgp_data.md).** A variant
  without a payload has the payload [`Nil`](../../type-level/nil.md).
- **The matchers serve [`Computer`](../components/computer.md) and
  [`AsyncComputer`](../components/async_computer.md).** For a component that can fail, put a
  [bundle](../combinators/index.md#bundles-and-single-promotions) around the matcher, as
  `PromoteComputer<MatchWithHandlers<..>>`.
- **The builders serve [`Computer`](../components/computer.md),
  [`TryComputer`](../components/try_computer.md), and [`Handler`](../components/handler.md).** They
  ignore their input, so call them with `()`.
- **An enum without variants and a struct without fields** do not work here. This is an open bug.
- **[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the variant or the field** when a list
  is wrong:

  | The list | The error |
  | --- | --- |
  | Has no arm for `DewPoint` | ``variant `DewPoint` of `Reading` is not extracted`` |
  | Has two arms for `Temperature` | ``variant `Temperature` of `Reading` is already extracted`` |
  | Has an arm for `Wind` | ``missing variant `Wind` on `Reading` `` |
  | Has no part with `width` | ``field `width` of `Settings` is not set`` |
  | Has two parts with `width` | ``field `width` of `Settings` is already set`` |
  | Has a part with `height` | ``missing field `height` on `Settings` `` |

## The constructs

These match an enum:

| Construct | Its list |
| --- | --- |
| [`MatchWithFieldHandlers`](./match_with_field_handlers.md) | Comes from the enum, and the handler gets the name with each payload |
| [`MatchWithValueHandlers`](./match_with_value_handlers.md) | Comes from the enum, and the handler gets the payload alone |
| [`MatchWithHandlers`](./match_with_handlers.md) | Is written by hand |
| [`MatchFirstWithHandlers`](./match_first_with_handlers.md) | The same, for a pair of the enum and something else |

These stand in a list of arms:

| Construct | What it does |
| --- | --- |
| [`ExtractFieldAndHandle`](./extract_field_and_handle.md) | Handles one variant |
| [`HandleFieldValue`](./handle_field_value.md) | Drops the name from the payload |
| [`DowncastAndHandle`](./downcast_and_handle.md) | Handles several variants, as a smaller enum |

These build a struct:

| Construct | What it does |
| --- | --- |
| [`BuildAndMergeOutputs`](./build_and_merge_outputs.md) | Joins parts that are structs |
| [`BuildWithHandlers`](./build_with_handlers.md) | Runs a list of the two steps below |
| [`BuildAndMerge`](./build_and_merge.md) | Adds a part that is a struct |
| [`BuildAndSetField`](./build_and_set_field.md) | Adds one field |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
