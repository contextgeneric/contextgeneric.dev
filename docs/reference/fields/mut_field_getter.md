---
title: 'MutFieldGetter — a provider that writes'
description: 'The trait of the CGP providers that lend a field mutably, for a getter with &mut self. UseField and UseFieldRef implement it.'
sidebar_label: 'MutFieldGetter'
sidebar_position: 15
slug: /reference/traits/field-access/mut_field_getter
---

# `MutFieldGetter`

`MutFieldGetter<Context, Tag>` is the trait of the providers that lend a [field](./index.md) mutably
in [Context-Generic Programming (CGP)](/docs/). A [`#[cgp_getter]`](./cgp_getter.md) whose method
takes `&mut self` asks for it. You meet it in expansions and errors, and name
[`UseField`](./use_field.md) in the table:

```rust
use cgp::core::field::impls::UseField;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasCounter {
    fn counter(&mut self) -> &mut u64;
}

#[derive(HasField)]
pub struct App {
    pub request_count: u64,
}

delegate_components! {
    App {
        CounterGetterComponent: UseField<Symbol!("request_count")>,
    }
}
```

## Forms

```rust
pub trait MutFieldGetter<Context, Tag>: FieldGetter<Context, Tag> {
    fn get_field_mut(context: &mut Context, tag: PhantomData<Tag>) -> &mut Self::Value;
}
```

It comes from `cgp::core::field::traits`. `UseField` implements it, and so does
[`UseFieldRef`](./use_field_ref.md) for a field with `AsMut`. A provider of your own implements
[`FieldGetter`](./field_getter.md) too, which is its supertrait.

## Errors

**Providers that cannot write.** These are open bugs. [`ChainGetters`](./chain_getters.md) and
[`WithContext`](../wiring/with_context.md) do not implement the trait, so a `&mut self` getter with
one of them fails its check with `E0277`.

Source:
[`has_field_mut.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/has_field_mut.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
