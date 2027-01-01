---
title: 'ConcatPath — join two paths'
description: 'The Rust trait with which CGP adds the type parameters of a component to a path, before it looks the path up in a wiring table.'
sidebar_label: 'ConcatPath'
sidebar_position: 10
slug: /reference/traits/formatting/concat_path
---

# `ConcatPath`

`ConcatPath` joins two [paths](./path.md) into one type. [Context-Generic Programming (CGP)](/docs/)
uses it in the impls of [`RedirectLookup`](./redirect_lookup.md), to add the type parameters of a
component to its path in a [namespace](./index.md). Your own code needs it only to compute a path
from generic parameters.

```rust
use cgp::core::base::traits::ConcatPath;
use cgp::prelude::*;

// `UserPath<u8>` is the same type as `Path!(@app.user.u8)`.
pub type UserPath<Id> = <Path!(@app.user) as ConcatPath<Path!(@Id)>>::Output;
```

## Forms

```rust
pub trait ConcatPath<Other: ?Sized> {
    type Output: ?Sized;
}
```

The trait comes from `cgp::core::base::traits`. CGP implements it for every path that ends in `Nil`.
`Output` has the segments of the first path, and then those of `Other`.

In a generic function, give the parameters `?Sized`, because the output can be unsized:

```rust
pub fn join<First, Second>() -> PhantomData<<First as ConcatPath<Second>>::Output>
where
    First: ConcatPath<Second> + ?Sized,
    Second: ?Sized,
{
    PhantomData
}
```

Source:
[`concat_path.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/traits/concat_path.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
