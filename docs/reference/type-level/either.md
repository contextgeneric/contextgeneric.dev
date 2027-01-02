---
title: 'Either — a choice and the rest'
description: 'The cell behind Sum! in CGP. Implement a trait for Either and Void to walk a choice between any number of Rust types, such as an enum''s variants.'
sidebar_label: 'Either'
sidebar_position: 10
slug: /reference/types/either
---

# `Either`

`Either<Head, Tail>` is the first alternative of a [`Sum!`](./sum.md), or one of the rest. In
[Context-Generic Programming (CGP)](/docs/), you name it to build a value of a sum, to match on one,
or to walk any sum, as other traits walk a [list](./index.md):

```rust
use core::fmt::Display;

use cgp::core::field::types::{Either, Void};
use cgp::prelude::*;

pub trait Describe {
    fn describe(&self) -> String;
}

impl<Head, Tail> Describe for Either<Head, Tail>
where
    Head: Display,
    Tail: Describe,
{
    fn describe(&self) -> String {
        match self {
            Either::Left(head) => head.to_string(),
            Either::Right(tail) => tail.describe(),
        }
    }
}

impl Describe for Void {
    fn describe(&self) -> String {
        match *self {}
    }
}

pub fn describe_flag(flag: bool) -> String {
    let token: Sum![u32, bool] = Either::Right(Either::Left(flag));

    token.describe()
}
```

`describe_flag(true)` returns `"true"`. The impl for [`Void`](./void.md) never runs, because the
type has no value.

## Forms

```rust
pub enum Either<Head, Tail> {
    Left(Head),
    Right(Tail),
}
```

The type comes from `cgp::core::field::types`. It implements `Clone`, `Debug`, `PartialEq`, and `Eq`
when both parts do.

The number of `Right`s says which alternative a value holds: `Left(a)` is the first,
`Right(Left(b))` the second, and `Right(Right(Left(c)))` the third.

## Errors

**A `Left` that is missing** gives an `E0308`. For a `Sum![u32, bool]`, `Either::Right(true)` is not
enough:

```text
expected `Either<bool, Void>`, found `bool`
```

Write `Either::Right(Either::Left(true))`.

Source:
[`sum.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/types/sum.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
