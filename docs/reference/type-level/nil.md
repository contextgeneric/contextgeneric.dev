---
title: 'Nil — the end of a list'
description: 'The empty list of CGP, which ends a Product!, a Symbol!, and a path, and which a Rust trait needs an impl for to walk a list.'
sidebar_label: 'Nil'
sidebar_position: 9
slug: /reference/types/nil
---

# `Nil`

`Nil` is the empty [list](./index.md) of [Context-Generic Programming (CGP)](/docs/). It ends a
[`Product!`](./product.md), the characters of a [`Symbol!`](./symbol.md), and a
[path](../namespaces/path.md).

```rust
use cgp::core::field::traits::ToFields;
use cgp::core::field::types::Nil;
use cgp::prelude::*;

#[derive(HasFields)]
pub struct Marker;

pub fn empty_lists() -> [Nil; 3] {
    [Nil, product![], Marker.to_fields()]
}
```

An empty `product![]` and the fields of a struct without fields are both `Nil`.

## Forms

```rust
pub struct Nil;
```

The type comes from `cgp::core::field::types`. It implements `Clone`, `Debug`, `Default`,
`PartialEq`, and `Eq`. A trait that walks a list has an impl for `Nil`, where the walk ends, as
[`Cons`](./cons.md) shows.

A [`Sum!`](./sum.md) ends in [`Void`](./void.md) instead. An empty list is a value, and a choice
between no types has none.

Source:
[`nil.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/types/nil.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
