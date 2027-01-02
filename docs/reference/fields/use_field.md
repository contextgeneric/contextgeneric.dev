---
title: 'UseField — read a field by another name'
description: 'The CGP provider that reads the field whose name you give it, in an #[implicit] argument, in the table of a context, or as a step of a chain.'
sidebar_label: 'UseField'
sidebar_position: 6
slug: /reference/providers/use_field
---

# `UseField`

`UseField<Tag>` is the [provider](/docs/reference/glossary#provider) of [Context-Generic Programming
(CGP)](/docs/) that reads the [field](./index.md) which `Tag` names. Use it where the field has
another name than the argument or the getter.

```rust
use cgp::core::field::impls::UseField;
use cgp::prelude::*;

#[cgp_fn]
pub fn greeting(
    &self,
    #[implicit(UseField<Symbol!("first_name")>)] name: &String,
) -> String {
    format!("Hello, {name}!")
}
```

## Forms

```rust
pub struct UseField<Tag>(pub PhantomData<Tag>);
```

`Tag` is [`Symbol!("first_name")`](../type-level/symbol.md) for a named field, and
[`Index<0>`](../type-level/index_type.md) for a field of a tuple struct. The provider works in these
places:

- **An [`#[implicit]`](./implicit.md#getters) argument.** A `&T` takes it as above. An owned value
  takes it inside [`CopyField`](./copy_field.md) or [`CloneField`](./clone_field.md), as
  `CopyField<UseField<Symbol!("age_in_years")>>`.
- **The table of a type with a [`#[cgp_getter]`](./cgp_getter.md),** as
  `NameGetterComponent: UseField<Symbol!("first_name")>`. The trait can have only one method.
- **A step of [`ChainGetters`](./chain_getters.md),** which reads a field inside another.
- **An [abstract type](../abstract-types/index.md),** which takes the type of the field. This form
  needs the alias [`WithField`](../wiring/with_field.md), as
  `ScalarTypeProviderComponent: WithField<Symbol!("width")>`.
- **A [`Computer`](../handlers/components/computer.md),** which passes the call on to the value in
  the field.

The provider chooses the field, and not its type. A getter that returns `&str` needs a `String`
there, and a [check](../checking/check_components.md) names a field of another type.

Source:
[`use_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/impls/use_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
