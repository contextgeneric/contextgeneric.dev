---
title: 'TakeField — take a field out of a builder'
description: 'Take one field out of an unfinished Rust struct by its name, as an owned value, and get the struct without it: the method and its errors.'
sidebar_label: 'TakeField'
sidebar_position: 4
slug: /reference/traits/builder/take_field
---

# `TakeField`

`take_field` takes one field out of an [unfinished struct](./index.md), in [Context-Generic
Programming (CGP)](/docs/). It returns the value, and the struct without it:

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, IntoBuilder, TakeField};
use cgp::prelude::*;

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn shout(person: Person) -> Person {
    let (first_name, rest) = person
        .into_builder()
        .take_field(PhantomData::<Symbol!("first_name")>);

    rest.build_field(PhantomData::<Symbol!("first_name")>, first_name.to_uppercase())
        .finalize_build()
}
```

Without the `build_field`, `rest` has no first name, and `finalize_build` does not compile. For a
known struct, `let Person { first_name, .. } = person;` takes a field out.

## Forms

```rust
pub trait TakeField<Tag> {
    type Value;
    type Remainder;

    fn take_field(self, _tag: PhantomData<Tag>) -> (Self::Value, Self::Remainder);
}
```

Import the trait from `cgp::core::field::traits`. `Remainder` is the same unfinished struct with the
field unset. Like [`BuildField`](./build_field.md), the trait has one impl for every type with
[`UpdateField`](./update_field.md), and you never write another.

To move every field of a struct into another one, call [`build_from`](../casts/can_build_from.md).

## Errors

**A field that is not set** is an `E0271`, since the trait asks for the state `IsPresent`.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says ``field `first_name` of `Person` is not
set``.

Source:
[`take_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/take_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
