---
title: 'Cons — an entry and the rest'
description: 'The cell behind Product! in CGP. Implement a trait for Cons and Nil to walk a list of Rust types of any length, or the fields of any struct.'
sidebar_label: 'Cons'
sidebar_position: 8
slug: /reference/types/cons
---

# `Cons`

`Cons<Head, Tail>` is the first entry of a [`Product!`](./product.md), and the rest of it. In
[Context-Generic Programming (CGP)](/docs/), you name it in a trait that walks a
[list](./index.md):

```rust
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

pub trait Length {
    const LENGTH: usize;
}

impl Length for Nil {
    const LENGTH: usize = 0;
}

impl<Head, Tail> Length for Cons<Head, Tail>
where
    Tail: Length,
{
    const LENGTH: usize = 1 + Tail::LENGTH;
}

pub const ROW_LENGTH: usize = <Product![u32, String, bool] as Length>::LENGTH;
```

`ROW_LENGTH` is `3`. Each step asks the rest for the same trait, until [`Nil`](./nil.md) ends the
list.

## Forms

```rust
pub struct Cons<Head, Tail>(pub Head, pub Tail);
```

The type comes from `cgp::core::field::types`. It is a tuple struct, so `Cons(head, tail)` builds
one and also takes it apart in a pattern. It implements `Clone`, `Debug`, `Default`, `PartialEq`,
and `Eq` when both parts do. `Copy` and `Hash` are missing.

Source:
[`cons.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/types/cons.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
