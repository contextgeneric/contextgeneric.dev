---
title: 'WithProvider — adapt a general provider'
description: 'The CGP adapter that lets one field getter or type provider serve any getter or abstract type, its five aliases, and the impls that the macros generate.'
sidebar_label: 'WithProvider'
sidebar_position: 5
slug: /reference/providers/with_provider
---

# `WithProvider`

`WithProvider<P>` turns a general provider `P` into the provider of one component, in a
[table](./index.md) of [Context-Generic Programming (CGP)](/docs/). A general provider reads a field
or names a type, and does not know for which trait it does so:

```rust
use cgp::core::component::WithProvider;
use cgp::core::field::traits::FieldGetter;
use cgp::prelude::*;

pub struct ReadVersion;

impl<Context, Tag> FieldGetter<Context, Tag> for ReadVersion {
    type Value = &'static str;

    fn get_field(_context: &Context, _tag: PhantomData<Tag>) -> &&'static str {
        &env!("CARGO_PKG_VERSION")
    }
}

#[cgp_getter]
pub trait HasVersion {
    fn version(&self) -> &&'static str;
}

pub struct App;

delegate_components! {
    App {
        VersionGetterComponent: WithProvider<ReadVersion>,
    }
}
```

`ReadVersion` alone would fail in this entry (`E0277`), since it does not implement the provider
trait of `HasVersion`.

## Forms

```rust
pub struct WithProvider<Provider>(pub PhantomData<Provider>);
```

Two macros generate the impl that makes this work:

| Trait | `Provider` has to implement |
| --- | --- |
| An abstract type with [`#[cgp_type]`](../abstract-types/cgp_type.md) | [`TypeProvider`](../abstract-types/has_type.md) |
| A [`#[cgp_getter]`](../fields/cgp_getter.md) with one method | [`FieldGetter`](../fields/field_getter.md), or [`MutFieldGetter`](../fields/mut_field_getter.md) for a `&mut self` |

A getter with several methods, and any other component, does not work with `WithProvider`.

The providers that come with CGP have an alias each:

| Alias | Stands for | Import from |
| --- | --- | --- |
| [`WithField<Tag>`](./with_field.md) | `WithProvider<UseField<Tag>>` | `cgp::core::field::impls` |
| [`WithFieldRef<Tag, Value>`](./with_field_ref.md) | `WithProvider<UseFieldRef<Tag, Value>>` | `cgp::core::field::impls` |
| [`WithType<T>`](./with_type.md) | `WithProvider<UseType<T>>` | `cgp::core::types` |
| [`WithDelegatedType<Table>`](./with_delegated_type.md) | `WithProvider<UseDelegatedType<Table>>` | `cgp::core::types` |
| [`WithContext`](./with_context.md) | `WithProvider<UseContext>` | `cgp::core::component` |

Two of them have a shorter form. For a getter, write [`UseField<Tag>`](../fields/use_field.md)
without `With`. For an abstract type, write the [`type`
statement](./delegate_components.md#the-type-statement).

## Expansion

For `HasScalarType` with the type `Scalar`, `#[cgp_type]` generates this impl. The names are
shortened:

```rust
impl<Provider, Type, Context> ScalarTypeProvider<Context> for WithProvider<Provider>
where
    Provider: TypeProvider<Context, ScalarTypeProviderComponent, Type = Type>,
{
    type Scalar = Type;
}
```

`#[cgp_getter]` does the same for a method, here `fn name(&self) -> &str`:

```rust
impl<Context, Provider> NameGetter<Context> for WithProvider<Provider>
where
    Provider: FieldGetter<Context, NameGetterComponent, Value = String>,
{
    fn name(context: &Context) -> &str {
        AsRef::as_ref(Provider::get_field(context, PhantomData::<NameGetterComponent>))
    }
}
```

The general provider gets the key of the component as its `Tag`.

Source:
[`with_provider.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/with_provider.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
