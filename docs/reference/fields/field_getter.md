---
title: 'FieldGetter — a provider for a field'
description: 'The trait of the CGP providers that lend a field, such as UseField and ChainGetters, and how to write a getter provider of your own.'
sidebar_label: 'FieldGetter'
sidebar_position: 14
slug: /reference/traits/field-access/field_getter
---

# `FieldGetter`

`FieldGetter<Context, Tag>` is the trait of the providers that lend a [field](./index.md) in
[Context-Generic Programming (CGP)](/docs/). [`UseField`](./use_field.md),
[`UseFieldRef`](./use_field_ref.md), and [`ChainGetters`](./chain_getters.md) implement it.
Implement it yourself for a read that they do not cover:

```rust
use cgp::core::field::traits::{FieldGetter, HasField};
use cgp::prelude::*;

pub struct Profile {
    pub display_name: String,
}

pub struct ReadDisplayName;

impl<Context, Tag> FieldGetter<Context, Tag> for ReadDisplayName
where
    Context: HasField<Symbol!("profile"), Value = Profile>,
{
    type Value = String;

    fn get_field(context: &Context, _tag: PhantomData<Tag>) -> &String {
        &context.get_field(PhantomData).display_name
    }
}

#[cgp_fn]
pub fn greeting(&self, #[implicit(ReadDisplayName)] name: &String) -> String {
    format!("Hello, {name}!")
}
```

`Profile` does not derive `HasField`, so a chain could not read its field.

## Forms

```rust
pub trait FieldGetter<Context, Tag> {
    type Value;

    fn get_field(context: &Context, _tag: PhantomData<Tag>) -> &Self::Value;
}
```

- **`Self`** is the provider, and `Context` the type with the field.
- **`Tag`** is the name under which the value is asked for. An
  [`#[implicit]`](./implicit.md#getters) argument asks under its own name, and a
  [`#[cgp_getter]`](./cgp_getter.md) under its key. Leave it a parameter, as above, to serve both.
- **`Value`** is the type that is lent.

The trait comes from `cgp::core::field::traits`. It is no component, so the provider is an ordinary
impl without a macro.

A table takes the provider inside [`WithProvider`](../wiring/with_provider.md), as
`NameGetterComponent: WithProvider<ReadDisplayName>`. Without it,
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says that `ReadDisplayName` "is not a provider
of" the getter.

Source:
[`has_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/has_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
