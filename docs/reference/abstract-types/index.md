---
title: 'Abstract types that each context chooses'
description: 'Write Rust code that names a type without fixing it, and let each program choose the type: #[cgp_type], #[use_type], and the type statement.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Abstract types

An [abstract type](/docs/reference/glossary#abstract-type) is a type that generic code names, and
that each program chooses for itself. The constructs on this page declare such a type in
[Context-Generic Programming (CGP)](/docs/), choose it, and use it.

## Example

`area` multiplies two numbers, and leaves their type open under the name `Scalar`:

```rust
use core::ops::Mul;

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Copy + Mul<Output = Self::Scalar>;
}

#[cgp_fn]
#[use_type(HasScalarType.Scalar)]
pub fn area(&self, #[implicit] width: Scalar, #[implicit] height: Scalar) -> Scalar {
    width * height
}
```

A window is measured in metres, and a screen in whole pixels. Each of the two
[contexts](/docs/reference/glossary#context) chooses its own number type:

```rust
#[derive(HasField)]
pub struct Window {
    pub width: f64,
    pub height: f64,
}

delegate_components! {
    Window {
        type scalar_type_provider::Scalar = f64;
    }
}

#[derive(HasField)]
pub struct Screen {
    pub width: u32,
    pub height: u32,
}

delegate_components! {
    Screen {
        type scalar_type_provider::Scalar = u32;
    }
}
```

`window.area()` returns an `f64`, and `screen.area()` a `u32`. The example takes three steps, with
one construct for each:

| Step | Construct | In the example |
| --- | --- | --- |
| Declare the type | [`#[cgp_type]`](./cgp_type.md) | On the trait `HasScalarType` |
| Use it by its name | [`#[use_type]`](./use_type.md) | On the function `area` |
| Choose it for a context | The [`type` statement](../wiring/delegate_components.md#the-type-statement) in `delegate_components!` | `f64` and `u32` |

## Why it is not a parameter

`area` could be written with a parameter, as `fn area<Scalar>`. Each caller of `area` then needs the
parameter as well, with its bounds. This holds even for a caller that never uses a number. With an
error type and a runtime beside it, such a list grows to `<Scalar, E, R>` in each signature.

An abstract type belongs to the context, so a function that does not use it does not mention it. Two
functions that do use `Scalar` also agree on it, because both mean the one of the context. [Abstract
types](/docs/concepts/abstract-types) explains the idea further. The most used abstract type is the
[error type](../error-handling/has_error_type.md) of a program.

## The type and its key

`#[cgp_type]` also writes a small module, `scalar_type_provider`. The `Scalar` in this module is not
a number type. It is the [key](/docs/reference/glossary#component-marker) under which a table stores
the choice. A context in a module of its own imports the key, and the statement gets shorter:

```rust
use crate::shapes::scalar_type_provider::Scalar;

delegate_components! {
    Window {
        type Scalar = f64;
    }
}
```

Import the key only where you write a table. In a signature, a bare `Scalar` should be the type, and
`#[use_type]` provides it. Editors propose the import of the key for an unknown `Scalar`, and the
word `type_provider` in its path shows you which one it is.

Your own struct can have the same name as the key, such as `Label`. Then name the key by its path,
as `type label_type_provider::Label = Label;`. With the imported key, `type Label = Label;` also
compiles, and sets the type to the key itself.

## Types that several contexts share

Several applications can share their types. Give these types a common
[prefix](../namespaces/prefix.md), and bind them in one table of their own:

```rust
#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasUserIdType {
    type UserId;
}

#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasQuantityType {
    type Quantity;
}

delegate_components! {
    new AppTypes {
        type user_id_type_provider::UserId = String;
        type quantity_type_provider::Quantity = u64;
    }
}
```

Each application then has one entry for all of them:

```rust
pub struct WebApp;

delegate_components! {
    WebApp {
        namespace DefaultNamespace;

        @app.types: AppTypes,
    }
}
```

A new type with this prefix needs one more statement in `AppTypes`, and no change in the
applications. An application cannot replace a single type of the table, since its own statement
would overlap with the entry (`E0119`). Put a type that applications choose separately under a
longer prefix, such as `@app.types.finance`, and let each application forward the prefixes that it
shares.

## When to use it

Declare an abstract type when your code has to name a type that its user should choose. In these
cases, something simpler is enough:

| You have | Write |
| --- | --- |
| A type that is the same in every program | The type itself |
| A type that only comes out of a field and stays in the body | A parameter with [`#[impl_generics]`](../dependencies/impl_generics.md) |
| A type that only one getter returns | An associated type in a [`#[cgp_auto_getter]`](../fields/cgp_auto_getter.md) trait |
| A type that belongs to a method, such as its result | An associated type in the [component](../components/cgp_component.md) of the method |
| A struct that holds abstract types | A type of a [`#[cgp_module]`](../functions/cgp_module.md) |

A parameter with `#[impl_generics]` is not enough for a type in a signature, such as the transaction
that a function returns. It is not enough for two functions that have to agree on a type either. One
of them may open the transaction, for example, and the other commit it.

The other constructs on this page serve special cases, such as code that builds a struct of a
module.

## Rules for the group

- **Imports:** `#[cgp_type]`, `#[use_type]`, and `UseType` are in the prelude. `HasType`,
  `TypeProvider`, and `UseDelegatedType` come from `cgp::core::types`, and `IsTypeComponent` from
  `cgp::core::component`. The key of the error type is in `cgp::core::error::error_type_provider`.
- **`type` statements stand before the entries** of their table.
- **A type with a prefix is bound by its path** in a context with `namespace DefaultNamespace;`, as
  `type @app.types.quantity_type_provider::Quantity = u32;`. The plain form conflicts with the
  prefix (`E0119`). CGP's own error type has such a prefix, and its page has [both
  forms](../error-handling/has_error_type.md).
- **Check the type.** A statement alone does not test the bounds of the type. With `String` for
  `Scalar`, the table of `Window` still compiles.
  [`check_components!`](../checking/check_components.md) on `ScalarTypeProviderComponent` finds the
  mistake, and [`cargo cgp check`](/docs/tooling/cargo-cgp/check) names both bounds:

  ```text
  = note: root causes:
            - [CGP-E134] the abstract type `Scalar` of `HasScalarType` is bound to `String` on `Window`, but it requires `Mul`
            - [CGP-E134] the abstract type `Scalar` of `HasScalarType` is bound to `String` on `Window`, but it requires `Copy`
  ```

  A type that the context never chose gives [a message of its
  own](../errors.md#when-an-abstract-type-is-not-bound).

- **The fields have to fit the choice.** If `Window` chose `f32` and kept its `f64` fields, each
  call of `area` would fail:

  ```text
  error[E0599]: [CGP-E003] field `width` on `Window` has type `f64`, but `<Window as HasScalarType>::Scalar` (`f32`) is required
  ```

- **Write the concrete type in the fields of a context,** as `width: f64`. A field can also name the
  abstract type, as `<Window as HasScalarType>::Scalar`. As the last field of the struct, it fails
  with an overflow (`E0275`), and so does any such field if the trait has `Send` as a supertrait.

## The constructs

You write these in your own code:

| Construct | What it does |
| --- | --- |
| [`#[cgp_type]`](./cgp_type.md) | Declares an abstract type |
| [`#[use_type]`](./use_type.md) | Lets a definition use the type by its name |
| [`#[use_type]` with `open`](./use_type_open.md) | Also opens the struct behind a type of a module |

These stand behind them. You meet them in expansions, errors, and older code:

| Construct | What it does |
| --- | --- |
| [`UseType`](./use_type_provider.md) | The provider that the `type` statement writes into a table |
| [`UseDelegatedType`](./use_delegated_type.md) | Looks a type up in a table of types |
| [`HasType`](./has_type.md) | An abstract type that is chosen by a tag |
| [`IsTypeComponent`](./is_type_component.md) | Marks the keys that the `type` statement accepts |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
