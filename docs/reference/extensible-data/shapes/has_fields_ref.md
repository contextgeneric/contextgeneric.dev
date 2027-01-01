---
title: 'HasFieldsRef — a shape of borrowed values'
description: 'The list of a Rust struct''s fields or an enum''s variants with a reference in the place of each value, and how to write a bound on it.'
sidebar_label: 'HasFieldsRef'
sidebar_position: 11
slug: /reference/traits/shape/has_fields_ref
---

# `HasFieldsRef`

`HasFieldsRef` names the [shape](./index.md#the-shape-of-a-type) of a type with a reference in the
place of each value. In [Context-Generic Programming (CGP)](/docs/),
[`#[derive(HasFields)]`](./derive_has_fields.md) implements it, and code that reads a value without
taking it has it in a bound.

```rust
use cgp::core::field::traits::HasFieldsRef;
use cgp::prelude::*;

#[derive(HasFields)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub type ConfigRef<'a> = <Config as HasFieldsRef>::FieldsRef<'a>;
```

`ConfigRef<'a>` is `Struct! { host: &'a String, port: &'a u16 }`. To get a value of it, call
[`to_fields_ref`](./to_fields_ref.md).

## Forms

```rust
pub trait HasFieldsRef {
    type FieldsRef<'a>
    where
        Self: 'a;
}
```

Import the trait from `cgp::core::field::traits`. It does not include
[`HasFields`](./has_fields.md), so a bound on it gives no `Fields`.

- **Every value gets a reference,** also one that is a reference already. A field of the type
  `&'b str` becomes `&'a &'b str`.
- **A variant without fields** stays `Nil`, since it has nothing to borrow.

## Errors

**A bound for every lifetime is too strict for a type that borrows.** `describe` from [the
example](./index.md#example) can also be written with `for<'a>`. It compiles, and then refuses this
call:

```rust
pub fn describe<T>(value: &T) -> String
where
    T: ToFieldsRef,
    for<'a> T::FieldsRef<'a>: DescribeEntries,
{
    value.to_fields_ref().describe_entries()
}

#[derive(HasFields)]
pub struct Word<'a> {
    pub text: &'a str,
}

pub fn describe_word(text: String) -> String {
    describe(&Word { text: &text })
}
```

rustc reports an `E0597`, `` `text` does not live long enough``, and says that the bound implies a
`'static` lifetime. In a check of the wiring, the same bound gives an `E0477`. Name one
lifetime instead, as `value: &'a T` with the bound `T::FieldsRef<'a>: DescribeEntries`.

Source:
[`has_fields.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/has_fields.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
