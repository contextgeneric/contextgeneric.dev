---
title: 'ExtractFieldAndHandle — one arm of a match'
description: 'The CGP provider that tests an enum for one variant, and runs a handler on its payload or returns the rest, for the list of MatchWithHandlers.'
sidebar_label: 'ExtractFieldAndHandle'
sidebar_position: 5
slug: /reference/providers/dispatch/extract_field_and_handle
---

# `ExtractFieldAndHandle`

`ExtractFieldAndHandle` is an arm for one variant in the list of a
[`MatchWithHandlers`](./match_with_handlers.md). It belongs to the [dispatch
combinators](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::core::field::traits::HasExtractor;
use cgp::extra::dispatch::{ExtractFieldAndHandle, HandleFieldValue};
use cgp::extra::handler::Computer;
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
    Humidity(u8),
}

#[cgp_computer]
pub fn show_humidity(percent: u8) -> String {
    format!("{percent} %")
}

pub type OnHumidity = ExtractFieldAndHandle<Symbol!("Humidity"), HandleFieldValue<ShowHumidity>>;

pub fn humidity(reading: Reading) -> Option<String> {
    OnHumidity::compute(&(), PhantomData::<()>, reading.to_extractor()).ok()
}
```

`humidity` runs the arm without a matcher, to show what it returns. For a `Humidity`, this is `Ok`
with the output of the handler. For a `Temperature`, it is `Err` with [the
rest](../../extensible-data/extraction/index.md#the-rest-of-a-match), which a matcher gives to the
next arm.

## Forms

```rust
pub struct ExtractFieldAndHandle<Tag, Provider = UseContext>(pub PhantomData<(Tag, Provider)>);
```

- **`Tag`** is the [`Symbol!`](../../type-level/symbol.md) with the name of the variant.
- **`Provider`** gets a [`Field<Tag, Value>`](../../type-level/field.md), the payload with its name.
  For a handler of the payload alone, put [`HandleFieldValue`](./handle_field_value.md) around it.
  Without a `Provider`, the field goes back to the [context](../../wiring/use_context.md).

The arm is a [`Computer`](../components/computer.md) or an
[`AsyncComputer`](../components/async_computer.md), as its handler is.

`ExtractFirstFieldAndHandle<Tag, Provider>` is the arm for
[`MatchFirstWithHandlers`](./match_first_with_handlers.md). Its input is a pair of the extractor and
another value, and its handler gets the pair `(Field<Tag, Value>, T)`.

Source:
[`extract_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/field_matchers/extract_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
