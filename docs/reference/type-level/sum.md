---
title: 'Sum! — a choice between types'
description: 'Write a choice between Rust types as one type, which CGP uses to describe the variants of an enum, and match on a value of it.'
sidebar_label: 'Sum!'
sidebar_position: 3
slug: /reference/macros/sum
---

# `Sum!`

`Sum![A, B, C]` is a [choice between types](./index.md): a value of it holds one of them.
[Context-Generic Programming (CGP)](/docs/) describes the variants of an enum in this way.

```rust
use cgp::core::field::types::Either;
use cgp::prelude::*;

pub type Token = Sum![u32, String, bool];

pub fn text(text: &str) -> Token {
    Either::Right(Either::Left(text.to_owned()))
}

pub fn length(token: Token) -> usize {
    match token {
        Either::Left(number) => number.to_string().len(),
        Either::Right(Either::Left(text)) => text.len(),
        Either::Right(Either::Right(Either::Left(_))) => 1,
    }
}
```

You seldom write a `Sum!` yourself.
[`#[derive(HasFields)]`](../extensible-data/shapes/derive_has_fields.md) writes the one of an enum,
and [`Enum!`](../extensible-data/shapes/enum.md) names it. Where you know the alternatives, a plain
`enum` is easier to read.

## Forms

The macro takes a list of types, which may be empty and may end with a comma. It has no counterpart
for a value, so build one with [`Either`](./either.md): `Left` picks the first alternative, and each
`Right` skips one.

## Expansion

```rust
// Sum![A, B, C]
Either<A, Either<B, Either<C, Void>>>
```

An empty sum is [`Void`](./void.md), a type without a value.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
SumInput -> ( Type ( `,` Type )* `,`? )?
```

Source:
[`types/sum.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/sum.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
