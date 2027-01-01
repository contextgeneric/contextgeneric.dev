---
title: 'CanDowncastFields — try the next enum'
description: 'Go on with the value that a downcast returned: try a second and a third Rust enum, with a compiler check that no variant is left, or narrow a borrow.'
sidebar_label: 'CanDowncastFields'
sidebar_position: 3
slug: /reference/traits/casting/can_downcast_fields
---

# `CanDowncastFields`

`downcast_fields` tries another enum after a [`downcast`](./can_downcast.md) that did not fit. It is
one of the [casts](./index.md) of [Context-Generic Programming (CGP)](/docs/):

```rust
use cgp::core::field::impls::{CanDowncast, CanDowncastFields};
use cgp::core::field::traits::FinalizeExtractResult;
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

#[derive(CgpData)]
pub enum MouseEvent {
    Click(u16),
}

pub fn device(event: Event) -> &'static str {
    match event.downcast(PhantomData::<KeyboardEvent>) {
        Ok(_) => "keyboard",
        Err(rest) => {
            let MouseEvent::Click(_) = rest
                .downcast_fields(PhantomData::<MouseEvent>)
                .finalize_extract_result();

            "mouse"
        }
    }
}
```

The two targets cover every variant of `Event`. So the last call has no error case, and
[`finalize_extract_result`](../extraction/finalize_extract_result.md) returns its value.

## Forms

```rust
pub trait CanDowncastFields<Target> {
    type Remainder;

    fn downcast_fields(self, _tag: PhantomData<Target>) -> Result<Target, Self::Remainder>;
}
```

Import the trait from `cgp::core::field::impls`. It works on any
[extractor](../extraction/index.md), and the rest of a downcast is one. The target needs the same
derives as for [`downcast`](./can_downcast.md).

Each call returns another type, so a chain of them cannot be a loop. The rest can also go to
[`extract_field`](../extraction/extract_field.md), for a single variant.

### A borrowed enum

A target whose payloads are references takes a value that stays where it is. Start with
[`extractor_ref`](../extraction/has_extractor_ref.md):

```rust
use cgp::core::field::traits::HasExtractorRef;
use cgp::core::field::types::Nil;

#[derive(CgpData)]
pub enum KeyboardRef<'a> {
    Key(&'a char),
    Quit(&'a Nil),
}

pub fn keyboard(event: &Event) -> Option<KeyboardRef<'_>> {
    event
        .extractor_ref()
        .downcast_fields(PhantomData::<KeyboardRef>)
        .ok()
}
```

An empty variant such as `Quit` has the payload `&'a Nil` here. With
[`extractor_mut`](../extraction/has_extractor_mut.md), the payloads are `&'a mut char` and
`&'a mut Nil`.

## Errors

**The two methods are easy to mix up.** `downcast` is for an enum, and `downcast_fields` for the
rest. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) gives the right one for a `downcast` on a
rest:

```text
error[E0599]: [CGP-E050] an extractor of `Event` does not implement `HasExtractor`
...
= help: call `downcast_fields` in place of `downcast` on an extractor, with `use cgp::core::field::impls::CanDowncastFields;` in scope
```

**The targets of a chain cannot share a variant.** A second target with a `Key` fails with ``variant
`Key` of `Event` is already extracted``.

Source:
[`cast.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/cast.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
