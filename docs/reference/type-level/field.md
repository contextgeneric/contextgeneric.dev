---
title: 'Field — a value with its name'
description: 'The entry in the list of a struct''s fields or an enum''s variants: a Rust value whose name is part of its type, and how to build and read one.'
sidebar_label: 'Field'
sidebar_position: 5
slug: /reference/types/field
---

# `Field`

`Field<Tag, Value>` holds a value, and has its [name as a type](./index.md). In [Context-Generic
Programming (CGP)](/docs/), the list of a struct's fields has one for each field, and that of an
enum's variants one for each variant.

```rust
use cgp::core::field::traits::ToFields;
use cgp::core::field::types::{Cons, Field, Nil};
use cgp::prelude::*;

#[derive(HasFields)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub fn age(person: Person) -> u8 {
    let Cons(_name, Cons(age, Nil)) = person.to_fields();
    let age: Field<Symbol!("age"), u8> = age;

    age.value
}
```

Derives write these entries. You name a `Field` in code that [walks such a
list](./index.md#lists-that-generic-code-walks).

## Forms

```rust
pub struct Field<Tag, Value> {
    pub value: Value,
    pub phantom: PhantomData<Tag>,
}
```

The type comes from `cgp::core::field::types`. `Tag` is a [`Symbol!`](./symbol.md) for a name, and
an [`Index`](./index_type.md) for a position in a tuple struct.

- **Read the value** from the field `value`.
- **Build one** with `into()` or `Field::from`, as in
  `let name: Field<Symbol!("name"), String> = text.into();`. The tag comes from the expected type.
  Without one, the error is `E0282`.
- **`==` and `{:?}`** look at the value alone. Two fields with different tags are different types,
  and cannot be compared.
- **The text of the name** comes from the tag, through [`StaticString`](./static_string.md).

A `Field` takes as much space as its value. It implements `From`, `Debug`, `PartialEq`, and `Eq`,
and no other trait. So a list of fields cannot be cloned. Clone the struct instead, and take its
list again.

Source:
[`field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/types/field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
