---
title: 'Enum! — the shape of an enum'
description: 'Write the list of a Rust enum''s variants as a type, in the form of an enum body: its variants, the parts that are refused, and the expansion.'
sidebar_label: 'Enum!'
sidebar_position: 9
slug: /reference/macros/enum
---

# `Enum!`

`Enum! { Int(u64), Text(String) }` is the [shape](./index.md#the-shape-of-a-type) of an enum with
these variants. In [Context-Generic Programming (CGP)](/docs/), it is for an enum what
[`Struct!`](./struct.md) is for a struct:

```rust
use cgp::core::field::traits::FromFields;
use cgp::core::field::types::Either;
use cgp::prelude::*;

#[derive(HasFields)]
pub enum Value {
    Int(u64),
    Text(String),
}

pub fn from_shape<T>(shape: Enum! { Int(u64), Text(String) }) -> T
where
    T: FromFields<Fields = Enum! { Int(u64), Text(String) }>,
{
    T::from_fields(shape)
}

pub fn seven() -> Value {
    from_shape(Either::Left(7.into()))
}
```

`Either::Left` is the first variant, and `Either::Right(Either::Left(..))` the second, as in every
[`Sum!`](../../type-level/sum.md). For an enum of your own, write `<Value as HasFields>::Fields`.

## Forms

A variant has one of the three forms of Rust:

```rust
Enum! {
    Empty,
    Circle(f64),
    Rectangle { width: f64, height: f64 },
}
```

- **The brackets of a variant count.** Braces hold names with types, and parentheses hold types. The
  brackets of `Enum!` itself do not count.
- **Some spellings are one type.** `V`, `V()`, `V {}`, and `V(Nil)` are the same, and so are
  `V { a: u32 }` and `V(Struct! { a: u32 })`.
- **`V(u32)` and `V(Struct!(u32))` are two types.** The first holds the `u32`, and the second a list
  with one entry.
- **Every variant is accepted.** The derives that build or match an enum [take
  fewer](./derive_cgp_data.md#variants).

## Expansion

```rust
// Enum! { Circle(f64), Square(f64) }
Sum![Field<Symbol!("Circle"), f64>, Field<Symbol!("Square"), f64>]
```

An empty body is [`Void`](../../type-level/void.md).
[`#[derive(HasFields)]`](./derive_has_fields.md#enums) writes the same types, and its page has the
value of each form of a variant.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
EnumInput -> ( Variant ( `,` Variant )* `,`? )?

Variant   -> IDENTIFIER ( `(` TupleFields `)` | `{` NamedFields `}` )?
```

`TupleFields` and `NamedFields` are those of [`Struct!`](./struct.md#formal-grammar).

## Errors

The fields of a variant follow the rules of [`Struct!`](./struct.md#errors). On the variants, these
are refused too:

| Written | Message |
| --- | --- |
| An attribute, such as `#[default]` | `unsupported attribute` |
| `pub A` | ``an `Enum!` variant has no visibility; remove it`` |
| `A = 1` | ``an `Enum!` variant has no discriminant; remove the `= …` `` |
| `A, A` | ``duplicate variant `A` `` |
| `type(u8)` | ``expected identifier, found keyword `type` `` |
| `V { u8 }` | `a variant in braces holds named fields: ..` |
| `V(a: u8)` | `a variant in parentheses holds bare types: ..` |

A name that is no identifier, such as `Symbol!("a b")`, has no form here. Write such a list with
`Sum!`.

Source:
[`enum_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/shape/enum_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
