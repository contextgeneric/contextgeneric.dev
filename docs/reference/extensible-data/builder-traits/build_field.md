---
title: 'BuildField — set one field of a builder'
description: 'Set a field of an unfinished Rust struct by its name, in code that does not know the struct: the method, the bound, and the error for a second call.'
sidebar_label: 'BuildField'
sidebar_position: 3
slug: /reference/traits/builder/build_field
---

# `BuildField`

`build_field` sets one field of an [unfinished struct](./index.md), in [Context-Generic Programming
(CGP)](/docs/). Its first argument names the field:

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn person(first_name: String, last_name: String) -> Person {
    Person::builder()
        .build_field(PhantomData::<Symbol!("last_name")>, last_name)
        .build_field(PhantomData::<Symbol!("first_name")>, first_name)
        .finalize_build()
}
```

The order of the calls does not matter.

## Forms

```rust
pub trait BuildField<Tag> {
    type Value;
    type Output;

    fn build_field(self, _tag: PhantomData<Tag>, value: Self::Value) -> Self::Output;
}
```

Import the trait from `cgp::core::field::traits`. `Tag` is a
[`Symbol!`](../../type-level/symbol.md), or an [`Index`](../../type-level/index_type.md) for a tuple
struct. `Value` is the type of the field, and `Output` the same unfinished struct with the field
set.

- **In a bound,** name the field and its type, as in
  `Partial: BuildField<Symbol!("created_at"), Value = u64>`. The function then returns
  `Partial::Output`.
- **With such a bound, `PhantomData` is enough** as the argument, since only one field can be meant.
- **You never implement it.** CGP has one impl for every type with
  [`UpdateField`](./update_field.md), which the derive writes.

## Errors

**A field that is set already** is an `E0271`, since the trait asks for the state `IsNothing`:

```text
expected this to be `IsNothing`
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says ``field `first_name` of `Person` is already
set``. To replace a value, take it out first with [`take_field`](./take_field.md).

**A name that the struct lacks** is an `E0277`, whose help lists the fields that exist.

Source:
[`build_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/build_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
