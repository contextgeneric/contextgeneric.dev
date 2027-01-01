---
title: '#[cgp_type] — declare an abstract type'
description: 'Declare a type that each CGP context chooses in its wiring table: the generated names, bounds, parameters, name clashes, and the expansion.'
sidebar_label: '#[cgp_type]'
sidebar_position: 1
slug: /reference/macros/cgp_type
---

# `#[cgp_type]`

`#[cgp_type]` declares an [abstract type](./index.md) of [Context-Generic Programming
(CGP)](/docs/), which each [context](/docs/reference/glossary#context) then chooses in its table.

```rust
use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Copy;
}

pub struct App;

delegate_components! {
    App {
        type scalar_type_provider::Scalar = f64;
    }
}
```

`<App as HasScalarType>::Scalar` is now `f64`. Other definitions write `Scalar`, with
[`#[use_type]`](./use_type.md).

## Forms

The trait has one associated type, and nothing else. An ordinary impl also works, in place of the
table:

```rust
impl HasScalarType for App {
    type Scalar = f64;
}
```

### The generated names

The names come from the associated type, and not from the trait:

| Item | For `type Scalar` |
| --- | --- |
| Provider trait | `ScalarTypeProvider` |
| Key | `ScalarTypeProviderComponent` |
| Module with the short name of the key | `scalar_type_provider` |
| Short name of the key | `scalar_type_provider::Scalar` |

Both names of the key stand for the same type. The short one is for the `type` statement, and [only
for the module with the table](./index.md#the-type-and-its-key). A module that lists its exports has
to list the inner module too:

```rust
pub use types::{HasScalarType, ScalarTypeProviderComponent, scalar_type_provider};
```

The attribute takes the arguments of
[`#[cgp_component]`](../components/cgp_component.md#forms), and all of them can be left out:

- **`#[cgp_type(ProvideScalar)]`** renames the provider trait. The key is then
  `ProvideScalarComponent`, and the module `provide_scalar`.
- **`#[cgp_type { name: ScalarKey }]`** renames the key alone.

### Bounds

A bound on the type holds for every type that a context chooses. Besides the traits in scope, it can
name these:

- **The type itself,** as `type Scalar: Mul<Output = Self::Scalar>;`.
- **The context,** as `type Runner: From<Self>;`, on a trait with the supertrait `Sized`.
- **Another abstract type,** as `type Price: Into<Amount>;` under
  `#[use_type(HasAmountType.Amount)]`, or `Into<Self::Amount>` when `HasAmountType` is a supertrait.

The type can have the name of a trait in its bound, as `type Database: Database;`.

### Parameters

A trait with a type parameter has one type for each argument. `open` lets a table choose them
separately:

```rust
#[cgp_type]
pub trait HasLabelType<Kind> {
    type Label;
}

delegate_components! {
    App {
        open label_type_provider::Label;

        type @label_type_provider::Label.u32 = String;
        type @label_type_provider::Label.u64 = u8;
    }
}
```

A plain `type label_type_provider::Label = String;` chooses one type for all arguments. Lifetime
parameters work too, and so does a parameter with `?Sized`.

### Other attributes

[`#[prefix]`](../namespaces/prefix.md) and [`#[use_type]`](./use_type.md) work as on a component.
[`#[derive_dyn]`](../runtime-choice/derive_dyn.md) and
[`#[derive_dispatch]`](../enum-dispatch/derive_dispatch.md) are refused, since the trait has no
method.

### Types that it does not take

Two kinds of associated type need [`#[cgp_component]`](../components/cgp_component.md), and a
provider of your own:

- **An unsized type,** as `type Text: ?Sized;`. The declaration fails with `E0277`, on a type
  `__Type__` that you did not write.
- **A type with parameters or a `where` clause,** as `type Ref<'a>;`. The message is
  `generic associated type and where clause are not supported`.

```rust
#[cgp_component(TextTypeProvider)]
pub trait HasTextType {
    type Text: ?Sized;
}

#[cgp_impl(new UseStr)]
impl TextTypeProvider {
    type Text = str;
}
```

## Expansion

The macro writes the items of [`#[cgp_component]`](../components/cgp_component.md#expansion), whose
impls pass the type on. The trait of the example becomes:

```rust
pub trait HasScalarType {
    type Scalar: Copy;
}

pub trait ScalarTypeProvider<__Context__>:
    IsProviderFor<ScalarTypeProviderComponent, __Context__, ()>
{
    type Scalar: Copy;
}
```

The key stands in a private module, with its short name in a public one:

```rust
mod __has_scalar_type {
    pub struct ScalarTypeProviderComponent;

    pub mod scalar_type_provider {
        pub type Scalar = super::ScalarTypeProviderComponent;
    }
}
pub use __has_scalar_type::ScalarTypeProviderComponent;
pub use __has_scalar_type::scalar_type_provider;

impl IsTypeComponent for scalar_type_provider::Scalar {}
```

[`IsTypeComponent`](./is_type_component.md) lets the `type` statement accept the key. The macro also
writes two providers. [`UseType<T>`](./use_type_provider.md) chooses `T`, and the `type` statement
puts it into the table:

```rust
impl<__Type__, __Context__> ScalarTypeProvider<__Context__> for UseType<__Type__>
where
    __Type__: Copy,
{
    type Scalar = __Type__;
}
```

[`WithProvider<P>`](../wiring/with_provider.md) takes the type from a provider of
[`HasType`](./has_type.md), such as [`UseDelegatedType`](./use_delegated_type.md):

```rust
impl<__Provider__, __Type__, __Context__> ScalarTypeProvider<__Context__>
    for WithProvider<__Provider__>
where
    __Type__: Copy,
    __Provider__: TypeProvider<__Context__, ScalarTypeProviderComponent, Type = __Type__>,
{
    type Scalar = __Type__;
}
```

Each of the two comes with its [`IsProviderFor`](../checking/is_provider_for.md) impl.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
CgpTypeArgs -> CgpComponentArgs?    // see #[cgp_component]
```

Without a `provider`, its name is that of the associated type with `TypeProvider` behind it.

## Errors

**A key that is guessed from the trait,** as `HasScalarTypeComponent`, does not exist (`E0425`). The
key is `ScalarTypeProviderComponent`.

**Another item beside the type** gives `type trait should contain exactly one associated type item`.
A trait with a method takes `#[cgp_component]`.

**Names that clash.** Another item can have the name of one of the two modules beside the trait:

- Another item called `scalar_type_provider` in the same module fails with `E0255` or `E0252`.
  Rename the provider trait.
- Two traits that differ only in capitals, as `HasHTTPType` and `HasHttpType`, fail with `E0428`.
  Rename one of them.
- A `use super::*;` beside a second `HasScalarType` fails with `E0659`, and the message names
  `__has_scalar_type`. Import the names one by one, or rename the trait. You cannot use the path
  that the compiler proposes.

Source:
[`cgp_type/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_type)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
