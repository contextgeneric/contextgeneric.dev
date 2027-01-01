---
title: 'UseDelegatedType — look a type up in a table'
description: 'The type provider that resolves an abstract type by looking its tag up in a delegate_components! table, instead of fixing it to one concrete type.'
sidebar_label: 'UseDelegatedType'
sidebar_position: 5
slug: /reference/providers/use_delegated_type
---

# `UseDelegatedType`

Resolve an [abstract type](/docs/reference/glossary#abstract-type) by looking its tag up in a table, instead of fixing it to one concrete type.

## Overview

Under [Context-Generic Programming (CGP)](/docs/), a context chooses the types behind its traits,
and `UseDelegatedType<Components>` is for the case where the concrete type an abstract type resolves
to should itself be decided by a table. The plain [`UseType<T>`](./use_type_provider.md) provider binds an
abstract type to one fixed `T`. But sometimes a single provider must answer several abstract-type
components at once, or route each type tag to a different concrete type chosen elsewhere, such as
when a namespace or a [higher-order provider](/docs/reference/glossary#higher-order-provider)
supplies a coherent bundle of types. Hand-writing one `UseType` entry per tag would scatter that
decision; `UseDelegatedType` concentrates it into one `Components` table the provider consults. As
always, the [**context**](/docs/reference/glossary#context) (the type that implements the trait)
points its type components at the provider.

The mechanism is the same indirection [`UseDelegate`](../wiring/use_delegate.md) provides for behavioral
components, lifted to the type level. Where `UseDelegate<Components>` dispatches a *method call* to
whichever provider `Components` maps the active tag to, `UseDelegatedType<Components>` dispatches a
*type resolution* to whichever concrete type `Components` maps the tag to. Both read an entry out of a
[`DelegateComponent`](../wiring/delegate_component.md) table keyed by the tag, but one yields behavior
and the other yields a type. Like every CGP provider, it carries no runtime value.

## Usage

`UseDelegatedType` implements only the foundational [`TypeProvider`](./has_type.md), so a
[`#[cgp_type]`](./cgp_type.md) component is wired to it through its
[`WithDelegatedType`](../wiring/with_delegated_type.md) alias; see that page for the wiring form and a worked
example. Neither name is in the prelude, and both are imported from `cgp::core::types`.

The one place it is named directly is the built-in `TypeProviderComponent`, also imported from
`cgp::core::types`. There the lookup key is the `Tag` of `HasType<Tag>`, so the table maps tag types
to concrete types:

```rust
use core::marker::PhantomData;
use cgp::core::types::{HasType, TypeProviderComponent, UseDelegatedType};
use cgp::prelude::*;

pub struct ScalarTag;
pub struct IndexTag;

pub struct AppTypes;

delegate_components! {
    AppTypes {
        ScalarTag: f64,
        IndexTag: usize,
    }
}

pub struct App;

delegate_components! {
    App {
        TypeProviderComponent: UseDelegatedType<AppTypes>,
    }
}

pub fn types(
    scalar: PhantomData<<App as HasType<ScalarTag>>::Type>,
    index: PhantomData<<App as HasType<IndexTag>>::Type>,
) -> (PhantomData<f64>, PhantomData<usize>) {
    (scalar, index)
}
```

`App` answers `HasType<ScalarTag>` with `f64` and `HasType<IndexTag>` with `usize`, and `types`
compiles only because they are those types. `App` is an
[environmental context](/docs/reference/glossary#environmental-context), and `AppTypes` is a plain
table whose values are types rather than providers.

## When to use it

You choose `UseDelegatedType` by wiring its [`WithDelegatedType`](../wiring/with_delegated_type.md) alias, so
the guidance on when to answer several abstract types from one shared table, rather than fixing each
one with [`UseType`](./use_type_provider.md), lives with that alias, on
[`WithDelegatedType`](../wiring/with_delegated_type.md).

## Under the hood

`UseDelegatedType<Components>` implements [`TypeProvider`](./has_type.md) by looking the
type tag up in `Components` and reporting the delegate it finds as the abstract type:

```rust
#[cgp_provider(TypeProviderComponent)]
impl<Context, Tag, Components, Type> TypeProvider<Context, Tag> for UseDelegatedType<Components>
where
    Components: DelegateComponent<Tag, Delegate = Type>,
{
    type Type = Type;
}
```

The `where` clause is the whole of the behavior. `Components: DelegateComponent<Tag, Delegate = Type>`
reads the entry stored at key `Tag` in the table, and the impl sets the abstract `Type` to that
delegate. Because the lookup is keyed by `Tag`, one `UseDelegatedType<Components>` answers as many
distinct type tags as `Components` has entries, each resolving to its own concrete type. If the table
has no entry for a tag, the `DelegateComponent` bound is unsatisfied and the context does not implement
`HasType` for that tag. Contrast [`UseType<T>`](./use_type_provider.md), whose impl is unconditional and always
reports the single type `T`: `UseDelegatedType` adds exactly one level of indirection, the
`DelegateComponent` lookup.

## Related constructs

- [`UseType`](./use_type_provider.md) — the simpler sibling that fixes an abstract type to one concrete type.
- [`UseDelegate`](../wiring/use_delegate.md) — the behavioral counterpart that dispatches a method call through
  the same kind of table.
- [`DelegateComponent`](../wiring/delegate_component.md) — the table it reads.
- [`HasType` / `TypeProvider`](./has_type.md) — the abstract-type component it answers for.
- [`WithDelegatedType`](../wiring/with_delegated_type.md) — the alias you wire, and the home of the import and
  worked example.
- [`WithProvider`](../wiring/with_provider.md) — the adapter behind the `WithDelegatedType` alias.
- [`#[cgp_type]`](./cgp_type.md) — defines the abstract-type components it resolves.

The ideas behind it:

- [Abstract types](/docs/concepts/abstract-types) — the associated types a context chooses for itself,
  here from a shared table.

## Source

- Struct, `WithDelegatedType` alias, and the `TypeProvider` impl:
  [`use_delegated_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-type/src/impls/use_delegated_type.rs)
- The `HasType`/`TypeProvider` traits:
  [`has_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-type/src/traits/has_type.rs);
  `DelegateComponent`:
  [`delegate_component.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/traits/delegate_component.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
