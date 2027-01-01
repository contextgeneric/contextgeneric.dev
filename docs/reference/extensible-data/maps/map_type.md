---
title: 'MapType — how a field is stored'
description: 'The trait of the markers IsPresent, IsNothing, IsVoid, and IsOptional, which say what an unfinished Rust struct or enum holds for a field.'
sidebar_label: 'MapType'
sidebar_position: 3
slug: /reference/traits/type-level/map_type
---

# `MapType`

`MapType` is the trait of the [markers](./index.md) that say how an unfinished value stores a field,
in [Context-Generic Programming (CGP)](/docs/). The derives write types with these markers, and you
meet them in errors. `Map<T>` is what a marker stores for a field of the type `T`:

```rust
use cgp::core::field::impls::{IsNothing, IsOptional, IsPresent};
use cgp::core::field::traits::MapType;

pub type Set = <IsPresent as MapType>::Map<String>; // String
pub type NotSet = <IsNothing as MapType>::Map<String>; // ()
pub type Maybe = <IsOptional as MapType>::Map<String>; // Option<String>
```

## Forms

```rust
pub trait MapType {
    type Map<T>;
}
```

Import the trait from `cgp::core::field::traits`, and the markers from `cgp::core::field::impls`.
The [group page](./index.md#how-a-field-is-stored) lists them.

**A struct uses `IsNothing`, and an enum `IsVoid`.** A struct without a field still exists, so the
place holds a `()`. An enum cannot be a variant that is ruled out, so the place holds a type without
values.

**A bound can fix what a marker stores,** as `M: MapType<Map<String> = String>`.

### A marker of your own

A type with an impl of `MapType` can be a state too:

```rust
pub struct IsBoxed;

impl MapType for IsBoxed {
    type Map<T> = Box<T>;
}
```

[`update_field`](../builder-traits/update_field.md) puts a field into the new state, and a
[`TransformMap`](./transform_map.md) changes it back. All other methods, such as `get_field` and
`finalize_build`, know the markers of CGP alone.

CGP has two more markers, `TryPromoteProviders` and `ToBuildAndMergeHandler`, which are no states.
It uses them with [`MapFields`](./map_fields.md) to wrap each provider of a list.

Source:
[`map_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/map_type.rs),
and [the
markers](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/map_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
