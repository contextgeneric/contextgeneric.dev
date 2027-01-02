---
title: 'Index — a position as a type'
description: 'The tag with which CGP finds a field of a Rust tuple struct, which has a position and no name: how to wire, read, and print one.'
sidebar_label: 'Index'
sidebar_position: 6
slug: /reference/types/index_type
---

# `Index`

`Index<0>` is a number as a type. The fields of a tuple struct have no name, so [Context-Generic
Programming (CGP)](/docs/) finds them by this tag, where other fields have a [name as a
type](./index.md).

```rust
use cgp::core::field::impls::UseField;
use cgp::core::field::types::Index;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasCount {
    fn count(&self) -> u32;
}

#[derive(HasField)]
pub struct Tally(pub u32, pub String);

delegate_components! {
    Tally {
        CountGetterComponent: UseField<Index<0>>,
    }
}
```

`Tally(3, label).count()` returns `3`.

## Forms

```rust
pub struct Index<const I: usize>;
```

The type comes from `cgp::core::field::types`. Positions start at 0, as in `tally.0`.

- **In an [`#[implicit]`](../fields/implicit.md) argument,** name the position in the getter, as
  `#[implicit(CopyField<UseField<Index<0>>>)] count: u32`. The name of the argument alone finds no
  field of a tuple struct.
- **In a call,** write `tally.get_field(PhantomData::<Index<0>>)`.
- **`Display` and `Debug`** print the number, and ignore a width in the format.
  [`StaticString`](./static_string.md) does not take an `Index`.

## Errors

A position that does not exist is an error of the compiler, and never a panic. With `Index<5>` in
the call above, rustc lists the positions that `Tally` has (`E0277`). For a struct with a single
field, the error is an `E0308` that compares the two numbers.

Source:
[`index.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/types/index.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
