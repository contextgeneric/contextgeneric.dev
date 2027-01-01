---
title: 'UseType — the provider of one type'
description: 'The CGP provider that a type statement writes into a wiring table, to choose the concrete type behind an abstract type.'
sidebar_label: 'UseType'
sidebar_position: 4
slug: /reference/providers/use_type
---

# `UseType`

`UseType<T>` is the [provider](/docs/reference/glossary#provider) of [Context-Generic Programming
(CGP)](/docs/) that chooses `T` for an [abstract type](./index.md). A [`type`
statement](../wiring/delegate_components.md#the-type-statement) writes it for
you. These two tables mean the same:

```rust
delegate_components! {
    App {
        type scalar_type_provider::Scalar = f64;
    }
}

delegate_components! {
    TestApp {
        ScalarTypeProviderComponent: UseType<f64>,
    }
}
```

The provider and the attribute [`#[use_type]`](./use_type.md) are different things. The provider
chooses a type for a context, and the attribute lets a definition use the chosen type.

## Forms

```rust
pub struct UseType<Type>(pub PhantomData<Type>);
```

The struct is in the prelude. You meet its name in these places:

- **In older code,** which writes the entry in place of the statement.
- **In an entry where the statement cannot stand,** such as in the body of a `for` loop.
- **In errors,** as ``required for `UseType<String>` to implement ..``, when `String` lacks a
  [bound of the abstract type](./index.md#rules-for-the-group).

It provides every type of a [`#[cgp_type]`](./cgp_type.md#expansion) trait, for which the macro
writes an impl. It also provides [`HasType<Tag>`](./has_type.md), and gives the same type for every
tag. [`WithType<T>`](../wiring/with_type.md) is another name with the same effect.

Source:
[`use_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-type/src/impls/use_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
