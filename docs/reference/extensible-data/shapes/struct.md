---
title: 'Struct! — the shape of a struct'
description: 'Write the list of a Rust struct''s fields as a type, in the form of a struct body: both forms, the parts that are refused, and the expansion.'
sidebar_label: 'Struct!'
sidebar_position: 8
slug: /reference/macros/struct
---

# `Struct!`

`Struct! { name: String, age: u8 }` is the [shape](./index.md#the-shape-of-a-type) of a struct with
these fields. In [Context-Generic Programming (CGP)](/docs/), generic code names such a type in a
bound, in an impl, or in a wiring table:

```rust
use cgp::core::field::traits::FromFields;
use cgp::prelude::*;

#[derive(HasFields)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub fn rebuild<T>(fields: Struct! { name: String, age: u8 }) -> T
where
    T: FromFields<Fields = Struct! { name: String, age: u8 }>,
{
    T::from_fields(fields)
}

pub fn carol() -> Person {
    rebuild(product!["Carol".to_owned().into(), 25.into()])
}
```

`rebuild` returns any struct with these two fields. For a struct of your own, write
`<Person as HasFields>::Fields`, which stays right when a field is added.

## Forms

The body has names with types, or types alone:

```rust
Struct! { name: String, age: u8 }   // the body of `struct S { .. }`
Struct!(u64, String)                // the body of `struct S(..);`
Struct! {}                          // the body of `struct S;`
```

- **The entries decide the form,** since a macro cannot see the brackets around them.
  `Struct!(a: u8)` has a named field.
- **A keyword needs its raw form.** `Struct! { r#type: u8 }` has the name `type`, as with the
  derive.
- **One type is a list with one entry,** so `Struct!(u64)` is not `u64`.
- **It is a type.** To build a value, write [`product!`](../../type-level/product.md) and wrap each
  entry with `into()`, as `carol` does. To get one from a struct, call
  [`to_fields`](./to_fields.md).

[`cargo cgp`](/docs/tooling/cargo-cgp) prints shapes in this form, so you can copy one from an error
into your code.

A shape can also stand in the key of a [table](../../wiring/delegate_components.md). Here `App`
handles each shape with another provider:

```rust
delegate_components! {
    App {
        open ShapeDescriberComponent;

        @ShapeDescriberComponent.Struct! { x: f64, y: f64 }: DescribePoint,
        @ShapeDescriberComponent.Struct!(u8, u16): DescribePair,
    }
}
```

## Expansion

```rust
// Struct! { name: String, age: u8 }
Product![Field<Symbol!("name"), String>, Field<Symbol!("age"), u8>]

// Struct!(u64, String)
Product![Field<Index<0>, u64>, Field<Index<1>, String>]
```

An empty body is [`Nil`](../../type-level/nil.md). [`#[derive(HasFields)]`](./derive_has_fields.md)
writes the same types.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
StructInput -> NamedFields | TupleFields

NamedFields -> ( NamedField ( `,` NamedField )* `,`? )?

NamedField  -> IDENTIFIER `:` Type

TupleFields -> ( Type ( `,` Type )* `,`? )?
```

`IDENTIFIER` includes raw names, and leaves out `_`.

## Errors

**Other parts of a struct body are refused,** each with a message of its own:

| Written | Message |
| --- | --- |
| An attribute or a doc comment | `unsupported attribute` |
| `pub name: String` | `a field of a type-level shape has no visibility; remove it` |
| `_: u8` | ``a field of a type-level shape must be named; `_` is not allowed`` |
| `a: u8, a: u16` | ``duplicate field `a` `` |
| `a: u8, u16` | `cannot mix named and positional fields: ..` |
| `type: u8` | `` `type` is a keyword: write the field name as `r#type` `` |
| `age: 25` | `expected a type: a type-level shape lists field types, not values` |

**An imported type is not found in the body.** With
[`#[use_type(HasErrorType.Error)]`](../../abstract-types/use_type.md), a bare `Error` in
`Struct! { .. }` fails with `E0425`, and rustc proposes `std::error::Error`. Write
`<Self as HasErrorType>::Error` there.

**Clippy's `type_complexity`** can report a shape inside another type. Give the shape a name with
`type`.

Source:
[`struct_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/shape/struct_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
