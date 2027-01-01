---
title: 'CanDowncast — turn an enum into a narrower one'
description: 'Convert a Rust enum into one with fewer variants when its value fits, by their names, or get the value back for the next attempt.'
sidebar_label: 'CanDowncast'
sidebar_position: 2
slug: /reference/traits/casting/can_downcast
---

# `CanDowncast`

`downcast` turns a value into an enum with fewer variants, if the value is one of them. It is one of
the [casts](./index.md) of [Context-Generic Programming (CGP)](/docs/):

```rust
use cgp::core::field::impls::CanDowncast;
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Event {
    Key(char),
    Quit,
    Click(u16),
}

#[derive(CgpData)]
pub enum KeyboardEvent {
    Key(char),
    Quit,
}

pub fn keyboard_events(events: Vec<Event>) -> Vec<KeyboardEvent> {
    events
        .into_iter()
        .filter_map(|event| event.downcast(PhantomData::<KeyboardEvent>).ok())
        .collect()
}
```

`.ok()` drops the other events. To go on with them, use the error, which is the value itself, and
pass it to [`downcast_fields`](./can_downcast_fields.md).

## Forms

```rust
pub trait CanDowncast<Target> {
    type Remainder;

    fn downcast(self, _tag: PhantomData<Target>) -> Result<Target, Self::Remainder>;
}
```

Import the trait from `cgp::core::field::impls`. CGP implements it for every pair of enums that
fits. `Remainder` is the [extractor](../extraction/index.md) of the source, in which the variants of
the target are ruled out. It is not the source enum, and has none of its derives.

[`CgpData`](../shapes/derive_cgp_data.md) has more than the cast needs:

| Enum | Needs |
| --- | --- |
| The source | [`ExtractField`](../shapes/derive_extract_field.md) |
| The target | [`HasFields`](../shapes/derive_has_fields.md) and [`FromVariant`](../shapes/derive_from_variant.md) |

## Errors

**Every variant of the target has to be in the source.** A variant that only the source has can lead
to an `Err` at run time. One that only the target has is an error of the compiler. For a target with
a variant `Touch`, [`cargo cgp check`](/docs/tooling/cargo-cgp/check) reports ``missing variant
`Touch` on `Event` ``.

**`assert_eq!` on the result** fails, because the error has neither `Debug` nor `PartialEq`. Compare
its `.ok()`.

Source:
[`cast.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/cast.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
