---
title: 'IntoBuilder — reopen a finished struct'
description: 'Turn a finished Rust struct back into an unfinished one with every field set, to take single fields out or replace them in generic code.'
sidebar_label: 'IntoBuilder'
sidebar_position: 2
slug: /reference/traits/builder/into_builder
---

# `IntoBuilder`

`into_builder` turns a finished struct into an [unfinished one](./index.md#the-state-of-a-field)
with every field set. Code in [Context-Generic Programming (CGP)](/docs/) can then replace a field
of a struct that it does not know:

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, IntoBuilder, TakeField};
use cgp::prelude::*;

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn rename(person: Person, last_name: String) -> Person {
    let (_old, rest) = person
        .into_builder()
        .take_field(PhantomData::<Symbol!("last_name")>);

    rest.build_field(PhantomData::<Symbol!("last_name")>, last_name)
        .finalize_build()
}
```

For a known struct like this one, `Person { last_name, ..person }` is shorter.

## Forms

```rust
pub trait IntoBuilder {
    type Builder;

    fn into_builder(self) -> Self::Builder;
}
```

Import the trait from `cgp::core::field::traits`.
[`#[derive(BuildField)]`](../shapes/derive_build_field.md) implements it. `Builder` is the
unfinished struct with every field set, such as `__PartialPerson<IsPresent, IsPresent>`.

The method takes the value. To read the fields of a value that has to stay, use
[`ToFieldsRef`](../shapes/to_fields_ref.md).

Source:
[`has_builder.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/has_builder.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
