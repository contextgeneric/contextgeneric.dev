---
title: 'HasType — an abstract type by a tag'
description: 'The CGP component with one abstract type for each tag, its provider trait TypeProvider, and the alias TypeOf.'
sidebar_label: 'HasType'
sidebar_position: 6
slug: /reference/components/has_type
---

# `HasType`

`HasType<Tag>` is a [component](/docs/reference/glossary#component) of [Context-Generic Programming
(CGP)](/docs/) with one [abstract type](./index.md) for each tag. Most code declares a trait with
[`#[cgp_type]`](./cgp_type.md) instead, since `HasScalarType` says more than `HasType<ScalarTag>`.

```rust
use cgp::core::types::{HasType, TypeOf, TypeProviderComponent};
use cgp::prelude::*;

pub struct ScalarTag;
pub struct NameTag;

pub struct App;

delegate_components! {
    App {
        open TypeProviderComponent;

        type @TypeProviderComponent.ScalarTag = f64;
        type @TypeProviderComponent.NameTag = String;
    }
}

pub fn zero<Context>() -> TypeOf<Context, ScalarTag>
where
    Context: HasType<ScalarTag>,
    TypeOf<Context, ScalarTag>: Default,
{
    Default::default()
}
```

`zero::<App>()` returns the `f64` `0.0`.

## Forms

```rust
#[cgp_component(TypeProvider)]
#[derive_delegate(UseDelegate<Tag>)]
pub trait HasType<Tag> {
    type Type;
}

pub type TypeOf<Context, Tag> = <Context as HasType<Tag>>::Type;
```

All names come from `cgp::core::types`. `Tag` is any type that serves as a name. A table can choose
the types in these ways:

- **One for each tag,** with `open`, as above.
- **One for all tags,** as `type TypeProviderComponent = f64;`.
- **From a table of types,** with [`UseDelegatedType`](./use_delegated_type.md).

The key has no short name, so the statements use `TypeProviderComponent`.

### Your own type provider

The provider trait, `TypeProvider<Context, Tag>`, also serves the traits of `#[cgp_type]`. There the
tag is the key of the abstract type, and the entry names the provider inside
[`WithProvider`](../wiring/with_provider.md). This one computes a type from another one of the
context:

```rust
use cgp::core::component::WithProvider;
use cgp::core::types::{TypeProvider, TypeProviderComponent};
use cgp::prelude::*;

#[cgp_type]
pub trait HasItemType {
    type Item;
}

#[cgp_type]
pub trait HasListType {
    type List;
}

pub struct ListOfItems;

#[cgp_provider(TypeProviderComponent)]
impl<Context, Tag> TypeProvider<Context, Tag> for ListOfItems
where
    Context: HasItemType,
{
    type Type = Vec<Context::Item>;
}

pub struct Shop;

delegate_components! {
    Shop {
        type item_type_provider::Item = String;

        ListTypeProviderComponent: WithProvider<ListOfItems>,
    }
}
```

The `List` of `Shop` is a `Vec<String>`.

Source:
[`has_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-type/src/traits/has_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
