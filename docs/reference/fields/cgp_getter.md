---
title: '#[cgp_getter] — a getter each type wires'
description: 'Define a getter trait as a CGP component, so that each context names the field it reads, or computes the value: names, providers, and expansion.'
sidebar_label: '#[cgp_getter]'
sidebar_position: 4
slug: /reference/macros/cgp_getter
---

# `#[cgp_getter]`

`#[cgp_getter]` defines a getter trait as a [component](../components/index.md) of [Context-Generic
Programming (CGP)](/docs/). Each type then says in its table which [field](./index.md) the getter
reads.

```rust
use cgp::core::field::impls::UseField;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[derive(HasField)]
pub struct Person {
    pub first_name: String,
}

delegate_components! {
    Person {
        NameGetterComponent: UseField<Symbol!("first_name")>,
    }
}
```

`person.name()` reads the field `first_name`. When every type has a field `name`,
[`#[cgp_auto_getter]`](./cgp_auto_getter.md) gives the same trait without a table.

## Forms

The trait has the form that [`#[cgp_auto_getter]`](./cgp_auto_getter.md#forms) takes, with the same
return types and limits.

**The names** follow from the trait. `HasName` gives the provider trait `NameGetter` and the key
`NameGetterComponent`. Name the provider trait yourself as `#[cgp_getter(GetName)]`. You have to do
so when the trait does not start with the word `Has`. `Hashes` does not, since a lowercase letter
follows.

**A table can name one of these providers:**

| Provider | What it reads | For a trait with |
| --- | --- | --- |
| [`UseField<Symbol!("first_name")>`](./use_field.md) | The field with that name | One method |
| [`UseFields`](./use_fields.md) | For each method the field with its name | Any number of methods |
| [`WithProvider<..>`](../wiring/with_provider.md) around a [`FieldGetter`](./field_getter.md) | What that getter returns, such as [a field inside a field](./chain_getters.md) | One method |
| A provider of your own, with [`#[cgp_impl]`](../components/cgp_impl.md) | Anything, also a computed value | Any number of methods |

A type can also implement the trait by hand, without a table.

**The attributes** of a component work as well, such as [`#[prefix]`](../namespaces/prefix.md). Only
`#[derive_dyn]` and `#[derive_dispatch]` are refused.

## Expansion

The macro generates everything that [`#[cgp_component]`](../components/cgp_component.md#expansion)
does, and the impls of the first three providers in the table. For `UseField`, the name of the field
is a parameter:

```rust
impl<__Context__, __Tag__> NameGetter<__Context__> for UseField<__Tag__>
where
    __Context__: HasField<__Tag__, Value = String>,
{
    fn name(__context__: &__Context__) -> &str {
        AsRef::as_ref(HasField::get_field(__context__, PhantomData::<__Tag__>))
    }
}
```

`UseFields` has `Symbol!("name")` in place of `__Tag__`. `WithProvider` asks its provider, under the
key of the component:

```rust
impl<__Context__, __Provider__> NameGetter<__Context__> for WithProvider<__Provider__>
where
    __Provider__: FieldGetter<__Context__, NameGetterComponent, Value = String>,
{
    fn name(__context__: &__Context__) -> &str {
        AsRef::as_ref(__Provider__::get_field(__context__, PhantomData::<NameGetterComponent>))
    }
}
```

## Formal grammar

The argument is that of [`#[cgp_component]`](../components/cgp_component.md#formal-grammar), where
`provider` has a default.

## Errors

**`UseField` for a trait with two methods.** One name cannot serve both. [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) reports:

```text
error[E0277]: [CGP-E001] `UseField<Symbol!("foo")>` is not a provider of `FooBarGetter`
```

Use `UseFields`, or write a trait for each field.

**A trait without `Has`.** ``the `provider` key must be given`` means that the macro has no default
for the name of the provider trait.

The [errors of `#[cgp_auto_getter]`](./cgp_auto_getter.md#errors) hold here too, apart from the one
on forms without effect.

Source:
[`cgp_getter/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_getter)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
