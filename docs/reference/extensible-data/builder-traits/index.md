---
title: 'Build a struct one field at a time'
description: 'The traits that set, take, and change single fields of an unfinished Rust struct, in code that does not know the struct: HasBuilder and its relatives.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Builder traits

These traits of [Context-Generic Programming (CGP)](/docs/) build a struct one field at a time. A
function can set a field without knowing which struct it works on.

## Example

`stamp` sets the field `created_at` of any unfinished struct that lacks it:

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

pub fn stamp<Partial>(partial: Partial, now: u64) -> Partial::Output
where
    Partial: BuildField<Symbol!("created_at"), Value = u64>,
{
    partial.build_field(PhantomData, now)
}

#[derive(BuildField)]
pub struct Order {
    pub item: String,
    pub created_at: u64,
}

pub fn new_order(item: String, now: u64) -> Order {
    stamp(Order::builder(), now)
        .build_field(PhantomData::<Symbol!("item")>, item)
        .finalize_build()
}
```

A `Comment` with the same field can use `stamp` as well, before or after its other fields are set.

## The state of a field

`Order::builder()` returns an `Order` that has no fields yet, a [partial
record](/docs/reference/glossary#partial-record). Its type has a marker for each field, which is
`IsNothing` or `IsPresent`. The calls of `new_order` go through these types:

| After | `item` | `created_at` |
| --- | --- | --- |
| `Order::builder()` | `IsNothing` | `IsNothing` |
| `stamp(..)` | `IsNothing` | `IsPresent` |
| `.build_field(..)` | `IsPresent` | `IsPresent` |

`finalize_build` exists for the last type alone. So the compiler refuses an `Order` without its
`item`, and nothing is checked while the program runs. [Extensible
records](/docs/concepts/extensible-records) explains the idea.

## When to use it

Most programs build an application with [builder functions](../builder-functions/index.md), which
write these calls for you. A struct that the code knows needs neither. `Order { item, created_at }`
checks the same, and `Order { item, ..order }` replaces one field.

Use the traits for code over structs that it does not know:

| You want to | Use |
| --- | --- |
| Set a field | [`BuildField`](./build_field.md) |
| Start from nothing, or from a finished value | [`HasBuilder`](./has_builder.md) or [`IntoBuilder`](./into_builder.md) |
| Take a field out, or replace it | [`TakeField`](./take_field.md) |
| Move all fields of another struct over | [`CanBuildFrom`](../casts/can_build_from.md) |
| Fill the rest with defaults, or set a field twice | [Optional fields](../optional-fields/index.md) |

Write a builder by hand when it has to check the fields against each other.

## Rules for the group

- **Imports:** the traits come from `cgp::core::field::traits`, and the derives are in the prelude.
  [`#[derive(BuildField)]`](../shapes/derive_build_field.md) is enough, and
  [`#[derive(CgpData)]`](../shapes/derive_cgp_data.md) includes it.
- **Each step returns another type.** A builder that is filled in a loop, or in one branch of an
  `if`, needs [optional fields](../optional-fields/index.md).
- **A field is set once.** To change it, take it out and set it again.
- **A missing field is found at the end.** Every unfinished value is correct until
  `finalize_build`.
- **[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the field** where rustc prints the
  types:

  | The call | The error |
  | --- | --- |
  | `finalize_build()` without the `item` | ``field `item` of `Order` is not set`` |
  | A second `build_field` for the `item` | ``field `item` of `Order` is already set`` |
  | `build_field` for a `price` | ``missing field `price` on `Order` `` |

## The constructs

These are the calls of a build:

| Construct | What it does |
| --- | --- |
| [`HasBuilder`](./has_builder.md) | Starts with no field set |
| [`IntoBuilder`](./into_builder.md) | Starts from a value, with every field set |
| [`BuildField`](./build_field.md) | Sets a field |
| [`TakeField`](./take_field.md) | Takes a field out |
| [`FinalizeBuild`](./finalize_build.md) | Returns the finished struct |

Two more traits stand behind them:

| Construct | What it does |
| --- | --- |
| [`UpdateField`](./update_field.md) | Changes the state of a field, in either direction |
| [`PartialData`](./partial_data.md) | Names the struct that an unfinished value is for |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
