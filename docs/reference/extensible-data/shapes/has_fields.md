---
title: 'HasFields — name the shape of a type'
description: 'The trait behind the list of a Rust struct''s fields or an enum''s variants, for bounds of generic code that computes with the types alone.'
sidebar_label: 'HasFields'
sidebar_position: 10
slug: /reference/traits/shape/has_fields
---

# `HasFields`

`HasFields` names the [shape](./index.md#the-shape-of-a-type) of a type, in
[Context-Generic Programming (CGP)](/docs/). [`#[derive(HasFields)]`](./derive_has_fields.md)
implements it. With this trait alone, code can use the types of the fields, and needs no value:

```rust
use cgp::core::field::traits::HasFields;
use cgp::core::field::types::{Cons, Nil};
use cgp::prelude::*;

pub trait CountEntries {
    const COUNT: usize;
}

impl CountEntries for Nil {
    const COUNT: usize = 0;
}

impl<Entry, Rest: CountEntries> CountEntries for Cons<Entry, Rest> {
    const COUNT: usize = 1 + Rest::COUNT;
}

#[derive(HasFields)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub fn field_count<T>() -> usize
where
    T: HasFields,
    T::Fields: CountEntries,
{
    T::Fields::COUNT
}
```

`field_count::<Person>()` is 2.

## Forms

```rust
pub trait HasFields {
    type Fields;
}
```

Import the trait from `cgp::core::field::traits`. The page of the derive has the
[shape of each struct](./derive_has_fields.md#structs) and [of each
enum](./derive_has_fields.md#enums).

- **In a bound,** a shape can be open, as above, or fixed, as in
  `T: HasFields<Fields = Struct! { name: String, age: u8 }>`.
- **For one type,** write `<Person as HasFields>::Fields`. `Person::Fields` fails with `E0223`.
- **For a value in this shape,** ask for [`ToFields`](./to_fields.md),
  [`ToFieldsRef`](./to_fields_ref.md), or [`FromFields`](./from_fields.md).

Source:
[`has_fields.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/has_fields.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
