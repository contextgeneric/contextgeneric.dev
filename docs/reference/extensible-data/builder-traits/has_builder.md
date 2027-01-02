---
title: 'HasBuilder — start an empty build'
description: 'Start to build a Rust struct with none of its fields set, in code that knows the struct or is generic over it: the function builder() and its type.'
sidebar_label: 'HasBuilder'
sidebar_position: 1
slug: /reference/traits/builder/has_builder
---

# `HasBuilder`

`builder()` starts to [build a struct](./index.md) with none of its fields set. In [Context-Generic
Programming (CGP)](/docs/), the function can be called on a type parameter too:

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(BuildField)]
pub struct Tag {
    pub name: String,
}

pub fn named<Target, Partial>(name: String) -> Target
where
    Target: HasBuilder,
    Target::Builder: BuildField<Symbol!("name"), Value = String, Output = Partial>,
    Partial: FinalizeBuild<Target = Target>,
{
    Target::builder()
        .build_field(PhantomData, name)
        .finalize_build()
}

pub fn rust_tag() -> Tag {
    named("rust".to_owned())
}
```

`named` builds every struct whose only field is a `name`. For a known struct, the call is
`Tag::builder()`.

## Forms

```rust
pub trait HasBuilder {
    type Builder;

    fn builder() -> Self::Builder;
}
```

Import the trait from `cgp::core::field::traits`.
[`#[derive(BuildField)]`](../shapes/derive_build_field.md) implements it. `Builder` is the
unfinished struct with every field unset, such as `__PartialTag<IsNothing>`.

- **A struct without fields** is complete at once, so `Unit::builder().finalize_build()` compiles.
- **A function `builder` of your own** on the type is called in place of this one. Write
  `<Tag as HasBuilder>::builder()` then.

Source:
[`has_builder.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/has_builder.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
