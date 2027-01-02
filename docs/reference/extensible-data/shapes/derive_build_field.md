---
title: '#[derive(BuildField)] — a checked builder'
description: 'Give a Rust struct a builder whose type says which fields are set, so a missing field does not compile: the generated type and its impls.'
sidebar_label: '#[derive(BuildField)]'
sidebar_position: 5
slug: /reference/derives/derive_build_field
---

# `#[derive(BuildField)]`

`#[derive(BuildField)]` gives a struct a builder that knows which fields are set. It is the part of
[`#[derive(CgpData)]`](./derive_cgp_data.md) that constructs a struct, in the [derives and
shapes](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn person(first_name: String, last_name: String) -> Person {
    Person::builder()
        .build_field(PhantomData::<Symbol!("first_name")>, first_name)
        .build_field(PhantomData::<Symbol!("last_name")>, last_name)
        .finalize_build()
}
```

## Forms

The derive takes no arguments. An enum is refused with ``expected `struct` ``. A field of a tuple
struct has its position as its name, as in `PhantomData::<Index<0>>`.

- **The fields can be set in any order,** each of them once.
- **A field that is set can be read** from the unfinished value, with
  [`get_field`](../../fields/has_field.md).
- **The struct itself gets nothing else.** To read its fields by name, derive
  [`HasField`](../../fields/derive_has_field.md) too. As the source of a
  [`build_from`](../casts/can_build_from.md), it needs [`HasFields`](./derive_has_fields.md) as
  well. The target of one needs only `BuildField`.
- **The unfinished value has no [wiring](./derive_cgp_data.md#wiring-of-an-unfinished-struct).**
  `CgpData` and `CgpRecord` add it.

The [builder traits](../builder-traits/index.md) have all methods.

## Expansion

The derive writes a second struct, with a marker for each field. `IsPresent` stores the value, and
`IsNothing` stores `()`:

```rust
/// The partial builder for [`Person`].
pub struct __PartialPerson<__F0__: MapType, __F1__: MapType> {
    pub first_name: <__F0__ as MapType>::Map<String>,
    pub last_name: <__F1__ as MapType>::Map<String>,
}
```

It is as visible as `Person`, and has none of its attributes. A build starts with each marker at
`IsNothing`, and can end only when all are `IsPresent`:

```rust
impl HasBuilder for Person {
    type Builder = __PartialPerson<IsNothing, IsNothing>;

    fn builder() -> Self::Builder {
        __PartialPerson { first_name: (), last_name: () }
    }
}

impl FinalizeBuild for __PartialPerson<IsPresent, IsPresent> {
    fn finalize_build(self) -> Self::Target {
        Person { first_name: self.first_name, last_name: self.last_name }
    }
}
```

Each field has an impl that changes its marker, and one that reads it once it is set:

```rust
impl<__M1__: MapType, __M2__: MapType, __F1__: MapType>
    UpdateField<Symbol!("first_name"), __M2__> for __PartialPerson<__M1__, __F1__>
{
    type Value = String;
    type Mapper = __M1__;
    type Output = __PartialPerson<__M2__, __F1__>;

    fn update_field(
        self,
        _tag: PhantomData<Symbol!("first_name")>,
        __value__: __M2__::Map<Self::Value>,
    ) -> (__M1__::Map<Self::Value>, Self::Output) {
        (
            self.first_name,
            __PartialPerson { first_name: __value__, last_name: self.last_name },
        )
    }
}

impl<__F1__: MapType> HasField<Symbol!("first_name")> for __PartialPerson<IsPresent, __F1__> {
    type Value = String;

    fn get_field(&self, tag: PhantomData<Symbol!("first_name")>) -> &Self::Value {
        &self.first_name
    }
}
```

There are also impls of [`IntoBuilder`](../builder-traits/into_builder.md), which starts from a
finished value, and [`PartialData`](../builder-traits/partial_data.md). `build_field` and
[`take_field`](../builder-traits/take_field.md) come from CGP, for every type with `UpdateField`.

## Errors

**A missing field** is an `E0599` on `finalize_build`. In rustc's message, look for the `IsNothing`
in the type. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the field:

```text
error[E0599]: [CGP-E050] field `last_name` of `Person` is not set
```

**Reading a field that is not set** can give an `E0308` that compares two names. rustc does this
when only one other field is set.

**Some structs are refused,** such as one with a default on a generic parameter. The page of
[`CgpData`](./derive_cgp_data.md#errors) has the list.

Source:
[`derive_builder/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_data/derive_builder)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
