---
title: 'Convert structs and enums by their names'
description: 'Turn a value of one Rust enum into another with the same variants, or move the fields of one struct into another, without a match or a field list.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Casts

These traits of [Context-Generic Programming (CGP)](/docs/) convert between two enums, or between
two structs, whose variants or fields have the same names.

## Example

A program sends its events to one handler for the keyboard and one for the mouse. Each handler has
an enum of its own:

```rust
use cgp::core::field::impls::{CanDowncast, CanDowncastFields};
use cgp::core::field::traits::FinalizeExtractResult;
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Event {
    Key(char),
    Quit,
    Click(u16),
    Scroll(i32),
}

#[derive(CgpData)]
pub enum KeyboardEvent {
    Key(char),
    Quit,
}

#[derive(CgpData)]
pub enum MouseEvent {
    Click(u16),
    Scroll(i32),
}

pub fn handle(event: Event) -> String {
    match event.downcast(PhantomData::<KeyboardEvent>) {
        Ok(event) => handle_keyboard(event),
        Err(rest) => handle_mouse(
            rest.downcast_fields(PhantomData::<MouseEvent>)
                .finalize_extract_result(),
        ),
    }
}
```

`handle` lists no variant. When `Event` and `MouseEvent` both get a variant `Press`, it stays as it
is. When `Event` alone gets one, `handle` stops compiling, because no handler takes it.

## Wider and narrower

An **upcast** goes from `KeyboardEvent` to `Event`, which has all of its variants. It always works,
so [`upcast`](./can_upcast.md) returns an `Event`.

A **downcast** goes the other way, and the value may not fit. So [`downcast`](./can_downcast.md)
returns a `Result`. Its error is the value itself, of a type that says which variants are ruled out.
`downcast_fields` can try the next target with it.

For structs, [`build_from`](./can_build_from.md) moves all fields of one into the
[builder](../builder-traits/index.md) of another. The result is complete when every field of the
target is set.

All casts go by the names, and are resolved when the program is compiled. [Extensible
variants](/docs/concepts/extensible-variants) and [extensible
records](/docs/concepts/extensible-records) explain the ideas.

## When to use it

Between two types of your own, a `From` impl or a `match` is often clearer, and can do more than
match names. Use a cast when the types do not know each other, or when the code is generic over one
of them:

| You want to | Use |
| --- | --- |
| Return a few variants, and let the caller have its larger enum | [`CanUpcast`](./can_upcast.md) |
| Send each part of an enum to code that knows only that part | [`CanDowncast`](./can_downcast.md), then [`CanDowncastFields`](./can_downcast_fields.md) |
| Assemble a struct from smaller ones | [`CanBuildFrom`](./can_build_from.md) |
| The same, with defaults for the rest | [`build_with_default`](../optional-fields/can_build_with_default.md) |
| Give each variant a handler of its own | [`UseDispatch`](../../enum-dispatch/index.md) |
| Handle a single variant | [`ExtractField`](../extraction/extract_field.md) |

## Rules for the group

- **Imports:** the traits come from `cgp::core::field::impls`.
  [`#[derive(CgpData)]`](../shapes/derive_cgp_data.md) on both types is enough.
- **The name and the type both count.** A cast does not convert a `u32` into a `u64`. For the
  same reason, a recursive enum does not widen: a `Box<KeyExpr>` inside a `KeyExpr` is no
  `Box<Expr>`.
- **The order does not count.** The variants and fields can stand in any order.
- **A cast uses up its source,** apart from a downcast of a [borrowed
  enum](./can_downcast_fields.md#a-borrowed-enum).

## The constructs

| Construct | What it does |
| --- | --- |
| [`CanUpcast`](./can_upcast.md) | Turns an enum into a wider one |
| [`CanDowncast`](./can_downcast.md) | Turns an enum into a narrower one, or returns the rest |
| [`CanDowncastFields`](./can_downcast_fields.md) | Tries the next target with the rest |
| [`CanBuildFrom`](./can_build_from.md) | Moves the fields of a struct into a builder |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
