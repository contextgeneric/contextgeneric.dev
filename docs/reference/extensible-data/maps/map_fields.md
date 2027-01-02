---
title: 'MapFields — change every type in a list'
description: 'Compute a type-level list in Rust whose entries are all changed by the same marker, such as each one wrapped in an Option.'
sidebar_label: 'MapFields'
sidebar_position: 5
slug: /reference/traits/type-level/map_fields
---

# `MapFields`

`MapFields` changes every entry of a [type-level list](../../type-level/index.md) by one
[marker](./index.md), in [Context-Generic Programming (CGP)](/docs/). CGP uses it to wrap each
provider of a pipeline, and your code can compute a list with it:

```rust
use cgp::core::field::impls::IsOptional;
use cgp::core::field::traits::MapFields;
use cgp::prelude::*;

pub type Row = Product![String, u16, bool];

// Product![Option<String>, Option<u16>, Option<bool>]
pub type PartialRow = <Row as MapFields<IsOptional>>::Mapped;
```

## Forms

```rust
pub trait MapFields<Mapper> {
    type Mapped;
}
```

Import the trait from `cgp::core::field::traits`. It works on a
[`Product!`](../../type-level/product.md) and on a [`Sum!`](../../type-level/sum.md), and keeps
their length and order. `Mapper` is a [`MapType`](./map_type.md) marker, of CGP or of your own.

- **No value is changed.** To change the fields of a struct, use
  [`TransformMapFields`](./transform_map_fields.md).
- **An entry is changed as a whole.** In the [shape](../shapes/index.md) of a struct, each entry is
  a `Field` with its name. So `Struct! { port: u16 }` becomes a list of
  `Option<Field<Symbol!("port"), u16>>`, with the `Option` around the `Field`.
- **CGP has no trait that appends an entry or joins two lists.** Write one with an impl for
  [`Cons`](../../type-level/cons.md) and one for [`Nil`](../../type-level/nil.md).

## Errors

**A type that is no marker** is an `E0277`: ``the trait bound `Wrapped: MapType` is not satisfied``.

Source:
[`map_fields.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/map_fields.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
