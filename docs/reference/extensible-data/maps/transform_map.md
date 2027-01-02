---
title: 'TransformMap — say how a field changes'
description: 'Write a rule that fills or changes the fields of an unfinished Rust struct, with one impl for each state that a field can have before.'
sidebar_label: 'TransformMap'
sidebar_position: 1
slug: /reference/traits/type-level/transform_map
---

# `TransformMap`

`TransformMap` says how one field goes from one [state](./index.md#how-a-field-is-stored) to
another, in [Context-Generic Programming (CGP)](/docs/). You implement it for a type of your own.
This one fills a missing field from a trait of the program, and keeps a field that is set:

```rust
use cgp::core::field::impls::{IsNothing, IsPresent};
use cgp::core::field::traits::TransformMap;

pub trait Fallback {
    fn fallback() -> Self;
}

pub struct FillFallback;

impl<T> TransformMap<IsPresent, IsPresent, T> for FillFallback {
    fn transform_mapped(value: T) -> T {
        value
    }
}

impl<T: Fallback> TransformMap<IsNothing, IsPresent, T> for FillFallback {
    fn transform_mapped(_value: ()) -> T {
        T::fallback()
    }
}
```

[`TransformMapFields`](./transform_map_fields.md) applies it to a whole struct:

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder, TransformMapFields};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Server {
    pub host: String,
    pub port: u16,
}

impl Fallback for String {
    fn fallback() -> Self {
        "localhost".to_owned()
    }
}

impl Fallback for u16 {
    fn fallback() -> Self {
        8080
    }
}

pub fn local(port: u16) -> Server {
    let partial = Server::builder().build_field(PhantomData::<Symbol!("port")>, port);

    TransformMapFields::<FillFallback, IsPresent>::transform_map_fields(partial).finalize_build()
}
```

## Forms

```rust
pub trait TransformMap<M1: MapType, M2: MapType, T> {
    fn transform_mapped(value: M1::Map<T>) -> M2::Map<T>;
}
```

Import the trait from `cgp::core::field::traits`, and the states from `cgp::core::field::impls`.
`M1` is the state before, `M2` the state after, and `T` the type of the field. The state before
decides what the method gets:

| `M1` | The argument |
| --- | --- |
| `IsPresent` | `T` |
| `IsNothing` | `()` |
| `IsOptional` | `Option<T>` |

**Write one impl for each state that a field can have before.** For an [optional
builder](../optional-fields/index.md), `FillFallback` needs a third one, from `IsOptional`. An impl
can also be for one type alone, as `Trim` is for `String` on the [group page](./index.md).

CGP has two such types, [`TransformMapDefault`](../optional-fields/transform_map_default.md) and
[`TransformOptional`](../optional-fields/transform_optional.md).

## Errors

**A missing impl** is found where the change is applied. Without the impl from `IsPresent`, `local`
fails, because its `port` is set. The `E0277` names the field by its type alone:

```text
the trait bound `FillFallback: TransformMap<IsPresent, IsPresent, u16>` is not satisfied
```

When the set field stands before another one, rustc also prints an `E0271` on `UpdateField`, which
says nothing about the cause.

Source:
[`transform_map.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/transform_map.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
