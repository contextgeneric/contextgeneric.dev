---
title: 'CopyField — copy a field'
description: 'The CGP getter behind an owned #[implicit] argument. It copies the field, and it can copy a field with another name or one inside another field.'
sidebar_label: 'CopyField'
sidebar_position: 10
slug: /reference/providers/copy_field
---

# `CopyField`

`CopyField` copies a [field](./index.md) for an owned [`#[implicit]`](./implicit.md) argument in
[Context-Generic Programming (CGP)](/docs/). An argument without a getter, such as
`#[implicit] width: f64`, uses it already. Name it to copy a field that another getter reads.

```rust
use cgp::core::field::impls::{CopyField, UseField};
use cgp::prelude::*;

#[cgp_fn]
pub fn is_adult(
    &self,
    #[implicit(CopyField<UseField<Symbol!("age_in_years")>>)] age: u8,
) -> bool {
    age >= 18
}
```

## Forms

```rust
pub struct CopyField<Getter = UseContext>(pub PhantomData<Getter>);
```

- **`CopyField`** copies the field with the name of the argument.
- **`CopyField<Getter>`** copies what a [`FieldGetter`](./field_getter.md) reads, such as
  [`UseField<..>`](./use_field.md) or [`ChainGetters<..>`](./chain_getters.md).

The value needs `Copy`. This is checked where the function is used, on the type that the field has
there. For another type, borrow the field, or use [`CloneField`](./clone_field.md). The page of
`#[implicit]` shows [the error](./implicit.md#errors).

Source:
[`copy_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/copy_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
