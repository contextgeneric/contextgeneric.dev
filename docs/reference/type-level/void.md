---
title: 'Void — the end of a choice'
description: 'A Rust type without values, which ends a Sum! in CGP. It lets a match cover every variant without a wildcard, and needs an arm behind a reference.'
sidebar_label: 'Void'
sidebar_position: 11
slug: /reference/types/void
---

# `Void`

`Void` is a type without values. In [Context-Generic Programming (CGP)](/docs/), it ends a
[`Sum!`](./sum.md), as [`Nil`](./nil.md) ends the other [lists](./index.md).

```rust
use cgp::core::field::types::Either;
use cgp::prelude::*;

pub type Token = Sum![u32, bool];

pub fn weight(token: Token) -> u32 {
    match token {
        Either::Left(number) => number,
        Either::Right(Either::Left(_)) => 1,
    }
}

pub fn weight_by_reference(token: &Token) -> u32 {
    match token {
        Either::Left(number) => *number,
        Either::Right(Either::Left(_)) => 1,
        Either::Right(Either::Right(void)) => match *void {},
    }
}
```

After both alternatives, only a `Void` is left. No value of it can exist, so the first `match` is
complete without a wildcard. If you add a type to `Token`, both functions stop compiling until they
handle it.

## Forms

```rust
pub enum Void {}
```

The type comes from `cgp::core::field::types`. `match void {}` ends a branch that has a `Void`, and
returns whatever type the function needs.

[Extraction](../extensible-data/extraction/index.md) uses the same type for each variant of an enum
that it has ruled out. A `Result<T, Void>` cannot be an error, and
[`finalize_extract_result`](../extensible-data/extraction/finalize_extract_result.md) takes the `T`
out of it.

## Errors

**Behind a reference, the last arm is required.** Without it, `weight_by_reference` fails with
`E0004`, and the note gives the reason:

```text
= note: `Void` is uninhabited but is not being matched by value, so a wildcard `_` is required
```

The star in `match *void {}` is needed for the same reason.

Source:
[`sum.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/types/sum.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
