---
title: 'CanUpcast — turn an enum into a wider one'
description: 'Convert a Rust enum into another that has all of its variants, by their names and without a match: the call, the bound, the derives, and the errors.'
sidebar_label: 'CanUpcast'
sidebar_position: 1
slug: /reference/traits/casting/can_upcast
---

# `CanUpcast`

`upcast` turns an enum into another one that has at least the same variants, as one of the
[casts](./index.md) of [Context-Generic Programming (CGP)](/docs/). Here a queue of an application's
events takes the events of each part:

```rust
use cgp::core::field::impls::CanUpcast;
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

pub fn send<Part>(queue: &mut Vec<Event>, event: Part)
where
    Part: CanUpcast<Event>,
{
    queue.push(event.upcast(PhantomData));
}

pub fn quit(queue: &mut Vec<Event>) {
    send(queue, KeyboardEvent::Quit);
}
```

`KeyboardEvent` does not name `Event`, so it can come from a crate that does not know the
application. [The expression
example](/docs/projects/cgp-examples/expression/architecture#abstract-output-types) uses an upcast
in this way.

## Forms

```rust
pub trait CanUpcast<Target> {
    fn upcast(self, _tag: PhantomData<Target>) -> Target;
}
```

Import the trait from `cgp::core::field::impls`. CGP implements it for every pair of enums that
fits. The argument names the target, as in `event.upcast(PhantomData::<Event>)`, and a bare
`PhantomData` is enough where the type of the result is known.

[`CgpData`](../shapes/derive_cgp_data.md) has more than the cast needs:

| Enum | Needs |
| --- | --- |
| The source | [`HasFields`](../shapes/derive_has_fields.md) and [`ExtractField`](../shapes/derive_extract_field.md) |
| The target | [`FromVariant`](../shapes/derive_from_variant.md) |

The cast [extracts](../extraction/extract_field.md) one variant of the source after the other, and
[builds](../extraction/from_variant.md) the same one in the target.

## Errors

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the variant that does not fit:

| The target | The error |
| --- | --- |
| `Letters` lacks the `Quit` of the source | ``missing variant `Quit` on `Letters` `` |
| `Bytes` has a `Key(u8)` | ``variant `Key` on `Bytes` has type `u8`, but `char` is required`` |

rustc prints the name as a list of characters, and its notes can name a private trait,
`FieldsExtractor`, which walks the variants.

**An enum with 14 variants or more takes long to check** on Rust 1.89 to 1.98.1, when `upcast` is
called as a method. The check takes seconds for 14 variants of the source, and minutes for 18. Rust
1.99 does not have the fault. On the earlier releases, name both types:

```rust
<KeyboardEvent as CanUpcast<Event>>::upcast(KeyboardEvent::Quit, PhantomData)
```

Source:
[`cast.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/cast.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
