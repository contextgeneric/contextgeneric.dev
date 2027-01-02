---
title: 'Product! — a list of types'
description: 'Write a list of Rust types with Product!, and a value of it with product!, for the steps of a pipeline or for code that walks any list.'
sidebar_label: 'Product! & product!'
sidebar_position: 2
slug: /reference/macros/product
---

# `Product!` & `product!`

`Product![A, B, C]` is a [list of types](./index.md), and `product![a, b, c]` is a value with one
entry for each of them. In [Context-Generic Programming (CGP)](/docs/), you write one mainly for the
steps of a [pipeline](../handlers/combinators/pipe_handlers.md):

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
use cgp::prelude::*;

#[cgp_computer]
pub fn double(value: u64) -> u64 {
    value * 2
}

#[cgp_computer]
pub fn describe(value: u64) -> String {
    format!("got {value}")
}

pub struct App;

delegate_components! {
    App {
        ComputerComponent: PipeHandlers<Product![Double, Describe]>,
    }
}
```

`App.compute(PhantomData::<()>, 5)` doubles the number and then describes it, and returns
`"got 10"`.

## Forms

Both macros take a list, which may be empty and may end with a comma:

```rust
pub type Row = Product![u32, String, bool];

pub fn first_row() -> Row {
    product![1, "hi".to_string(), true]
}
```

`Product!` stands where a type is expected, and `product!` where a value is. To take a value apart,
write the [cells](./cons.md) of the list: `let Cons(number, Cons(text, Cons(flag, Nil))) = row;`.

For the fields of a struct with their names, write [`Struct!`](../extensible-data/shapes/struct.md).
Where no generic code walks the list, a tuple is enough.

## Expansion

```rust
// Product![A, B, C]
Cons<A, Cons<B, Cons<C, Nil>>>

// product![a, b, c]
Cons(a, Cons(b, Cons(c, Nil)))
```

An empty list is [`Nil`](./nil.md).

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
ProductInput -> ( Type ( `,` Type )* `,`? )?

ProductExpr  -> ( Expression ( `,` Expression )* `,`? )?
```

## Errors

**The two names differ only in case,** and no message says so:

| Written | Error |
| --- | --- |
| `Product![1, 2]` as a value | ``expected one of: `for`, parentheses, `fn` ``, and more |
| `Product![x, y]` as a value | ``the usage of `Product!` is likely invalid in expression context`` |
| `product![u32, bool]` as a type | `E0214`, ``parenthesized type parameters may only be used with a `Fn` trait`` |

**Two lists that differ** give an `E0308`. Its note replaces the entries that agree with `_`, so the
one that is left is wrong. Here a function takes a `Product![u32, bool, u8]`, and gets a
`Product![u32, u8, u8]`:

```text
= note: expected struct `Cons<_, Cons<bool, _>>`
           found struct `Cons<_, Cons<u8, _>>`
```

A `Nil` against a `Cons` means that one of the lists is shorter.

Source:
[`types/product/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/product)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
