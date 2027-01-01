---
title: 'CloneField — clone a field'
description: 'The CGP getter that clones a field for an owned #[implicit] argument, such as a String, so that the clone is visible in the signature.'
sidebar_label: 'CloneField'
sidebar_position: 11
slug: /reference/providers/clone_field
---

# `CloneField`

`CloneField` clones a [field](./index.md) for an owned [`#[implicit]`](./implicit.md) argument in
[Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::core::field::impls::CloneField;
use cgp::prelude::*;

#[cgp_fn]
pub fn signature(&self, #[implicit(CloneField)] name: String) -> String {
    name + ", on behalf of the team"
}
```

The body takes the `String` apart or changes it, so it needs one of its own. If it only reads the
field, write `#[implicit] name: &str`, which clones nothing.

## Forms

```rust
pub struct CloneField<Getter = UseContext>(pub PhantomData<Getter>);
```

- **`CloneField`** clones the field with the name of the argument.
- **`CloneField<Getter>`** clones what a [`FieldGetter`](./field_getter.md) reads, such as
  [`UseField<..>`](./use_field.md) or [`ChainGetters<..>`](./chain_getters.md).

The value needs `Clone`. For a type with `Copy`, leave the getter out, since a bare argument [copies
the field](./copy_field.md).

Source:
[`clone_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/clone_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
