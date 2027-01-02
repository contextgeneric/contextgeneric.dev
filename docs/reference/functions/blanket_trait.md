---
title: '#[blanket_trait] — extend or alias traits'
description: 'Implement a Rust trait for every type that has its supertraits, from default methods, or give several traits one short name.'
sidebar_label: '#[blanket_trait]'
sidebar_position: 5
slug: /reference/macros/blanket_trait
---

# `#[blanket_trait]`

`#[blanket_trait]` implements a trait for every type that has its supertraits. In [Context-Generic
Programming (CGP)](/docs/), it adds a method on top of other traits [without any
wiring](./index.md), or gives several traits one name.

```rust
use core::fmt::Debug;

use cgp::core::macros::blanket_trait;

#[blanket_trait]
pub trait CanDescribe: Clone + Debug {
    fn describe(&self) -> String {
        format!("{self:?}")
    }
}

pub fn describe_twice<Value: CanDescribe>(value: &Value) -> String {
    let copy = value.clone();
    format!("{} and {copy:?}", value.describe())
}
```

Every type with `Clone` and `Debug` has `describe`, and `describe_twice(&1)` gives `1 and 1`.

## Forms

The macro is not in the prelude. Import it from `cgp::core::macros`.

- **A method or a constant** needs a default, which becomes the implementation.
- **An associated type** has no default. A supertrait [has to fix it](#associated-types).
- **Another item,** such as a macro call, is rejected.
- **Parameters of the trait** go to the impl too. A default of a parameter, as in
  `trait Go<T = u8>`, is not supported.
- **`#[blanket_trait(Ctx)]`** names the parameter for the type in the generated impl, in place of
  `__Context__`.

A trait without items is an alias, which stable Rust has no syntax for:

```rust
#[blanket_trait]
pub trait CloneDebug: Clone + Debug {}
```

### Supertraits are public

`describe_twice` clones its value with the bound `CanDescribe` alone. The supertraits are part of
what the trait promises, so a caller breaks when you remove one later. This is the main difference
from [`#[cgp_fn]`](./cgp_fn.md) with [`#[uses]`](../dependencies/uses.md), which hides what the
function needs. Use `#[cgp_fn]` for an operation, and `#[blanket_trait]` where callers should have
the supertraits.

### Associated types

An associated type gives a type of a supertrait a new name:

```rust
pub trait HasTypeAt<Tag> {
    type Type;
}

#[blanket_trait]
pub trait HasWidthType: HasTypeAt<Width, Type = Self::WidthType> {
    type WidthType: Clone;
}
```

Every type whose `HasTypeAt<Width>` has a `Clone` type then has a `WidthType`. The new name can be
that of the trait in its bound, as `type Error: Error`. Name the type as `Self::WidthType` in the
trait. The form `<Self as HasWidthType>::WidthType` is not supported, and neither is an associated
type with parameters. Both fail with `E0207`.

## Expansion

The macro keeps the trait, and writes an impl with the same bodies:

```rust
pub trait CanDescribe: Clone + Debug {
    fn describe(&self) -> String {
        format!("{self:?}")
    }
}

impl<__Context__> CanDescribe for __Context__
where
    __Context__: Clone + Debug,
{
    fn describe(&self) -> String {
        format!("{self:?}")
    }
}
```

An associated type becomes a parameter of the impl, which the supertrait fixes:

```rust
impl<__Context__, __WidthTypeType__> HasWidthType for __Context__
where
    __Context__: HasTypeAt<Width, Type = __WidthTypeType__>,
    __WidthTypeType__: Clone,
{
    type WidthType = __WidthTypeType__;
}
```

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
BlanketTraitArgs -> IDENTIFIER?
```

## Errors

**A missing import.** ``cannot find attribute `blanket_trait` in this scope`` means that the `use`
of `cgp::core::macros::blanket_trait` is missing.

**An impl of your own.** The generated impl covers every sized type with the supertraits. Another
impl for such a type fails with `E0119`. When one type should behave differently, use a
[`#[cgp_component]`](../components/cgp_component.md).

**A method without a default.** The error is `function item require implementation block`, and for a
constant `const item require implementation expression`.

**`#[deprecated]` and `#[must_use]`.** This is an open bug. The macro copies both to the impl, where
they give a warning.

Source:
[`blanket_trait.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/blanket_trait.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
