---
title: 'FromFields — rebuild a value from its shape'
sidebar_label: 'FromFields'
sidebar_position: 13
slug: /reference/traits/shape/from_fields
description: 'Rebuild a concrete struct or enum from the anonymous shape ToFields produced, as the return journey of a structural operation.'
---

# `FromFields`

Rebuilding a concrete value from its shape.

## Overview

In [Context-Generic Programming (CGP)](/docs/), [`ToFields`](./to_fields.md) takes a value apart
into an anonymous list of named entries. `FromFields` is the return journey. It closes the loop for generic code: decompose a value, work on
the entries without naming the type, and put a concrete value back together at the end. Both
directions go through the identical `Fields` type, so **the shapes line up by construction rather
than by check**: there is nothing to validate and nothing that can fail.

## Definition

`FromFields` adds one associated function to the shape trait it extends:

```rust
pub trait FromFields: HasFields {
    fn from_fields(fields: Self::Fields) -> Self;
}
```

It [supertraits](/docs/reference/glossary#supertrait) [`HasFields`](./has_fields.md), so
`from_fields` takes that trait's `Fields` shape and a bound on `FromFields` gives you `Fields` as
well. It is an associated function rather than a method, because there is no value to call it on, so
the call reads `Person::from_fields(fields)`, or `T::from_fields(fields)` in generic code.

## Usage

**It is not in the prelude.** Import it from `cgp::core::field::traits`. The impls come from
[`#[derive(HasFields)]`](./derive_has_fields.md), which emits all five shape traits
together.

The argument must be **exactly** `Self::Fields`: the same entries, the same tags, in the same order.
A shape that merely has the same field names in a different order is a different type and will not
be accepted, which makes the conversion total.

## Examples

A generic round trip through the shape, for a struct and an enum:

```rust
use cgp::core::field::traits::{FromFields, ToFields};
use cgp::prelude::*;

#[derive(Clone, Debug, Eq, PartialEq, HasFields)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

#[derive(Clone, Debug, PartialEq, HasFields)]
pub enum Shape {
    Circle(f64),
    Square(f64),
}

pub fn round_trip<T>(value: T) -> T
where
    T: ToFields + FromFields,
{
    T::from_fields(value.to_fields())
}

pub fn demo() {
    let config = Config {
        host: "localhost".to_owned(),
        port: 8080,
    };
    assert_eq!(round_trip(config.clone()), config);

    assert_eq!(round_trip(Shape::Square(2.0)), Shape::Square(2.0));
}
```

An enum rebuilds from a [`Sum!`](../../type-level/sum.md) rather than a product: the arm that is present
becomes the variant that is constructed.

## When to use it

**Bound on it when generic code produces a concrete value from entries it has assembled or
transformed.** Pair it with [`ToFields`](./to_fields.md) for a round trip, and require only one of
the two when only one direction happens.

- **[`ToFields`](./to_fields.md)** for the decomposition half.
- **[`HasFields`](./has_fields.md) alone** when the code names the shape and never builds a value.
- **The [builder family](../builder-traits/has_builder.md)** when the value is assembled *incrementally*,
  from pieces arriving at different times. `from_fields` needs the whole shape at once, already
  complete; [`HasBuilder`](../builder-traits/has_builder.md) tracks presence field by field, and the
  extensible builder pattern uses it.
- **[`FromVariant`](../extraction/from_variant.md)** when an enum is built from *one* named variant
  rather than from a whole shape. That is the far more common way to construct an enum generically.
- **A plain constructor** when the type is concrete. Nothing about `from_fields` improves on a
  struct literal where one can be written.

## Under the hood

The conversion destructures the `Cons` chain positionally and unwraps each entry's value.
`cargo cgp expand` on the example's `Config` shows:

```rust
impl FromFields for Config {
    fn from_fields(Cons(host, Cons(port, Nil)): <Self as HasFields>::Fields) -> Self {
        Self {
            host: host.value,
            port: port.value,
        }
    }
}
```

The shape is matched apart in the signature itself, one node per field, terminated by `Nil`. Because
the chain is built and matched in declaration order, this is the exact inverse of
[`to_fields`](./to_fields.md): nothing is looked up by name at run time, and the tags exist only to
make the types distinct. An enum's impl is the dual, a `match` down the `Either` chain, and the
example's `Shape` ends in an empty match on the `Void` terminator:

```rust
impl FromFields for Shape {
    fn from_fields(rest: <Self as HasFields>::Fields) -> Self {
        match rest {
            Either::Left(field) => {
                let field = field.value;
                Self::Circle(field)
            }
            Either::Right(rest) => {
                match rest {
                    Either::Left(field) => {
                        let field = field.value;
                        Self::Square(field)
                    }
                    Either::Right(rest) => match rest {}
                }
            }
        }
    }
}
```

## Common mistakes

**It is an associated function, not a method.** Write `T::from_fields(fields)`; there is no
receiver.

**The shape must match exactly.** Same tags, same value types, same order. Two structs with
identical field names in different orders have unrelated `Fields` types, and the mismatch is
reported against the whole chain rather than against the field that moved.

**A newtype's shape is the inner type**, not a one-element product, so `from_fields` on
`struct Wrapper(String)` takes a `String`.

**It supertraits [`HasFields`](./has_fields.md)**, so naming both in a bound is redundant.

**It cannot build a value incrementally.** The whole shape is required at once. Assembling from
independent pieces is [`HasBuilder`](../builder-traits/has_builder.md)'s job, and reaching for
`from_fields` there means constructing the complete product by hand first.

**There is no borrowing counterpart.** [`ToFieldsRef`](./to_fields_ref.md) has no `FromFieldsRef`,
because a borrowed shape cannot yield an owned value.

## Related constructs

- [`ToFields`](./to_fields.md): the reverse conversion, and the one usually written first.
- [`HasFields`](./has_fields.md): the supertrait that names the shape.
- [`ToFieldsRef`](./to_fields_ref.md) and [`HasFieldsRef`](./has_fields_ref.md): the borrowed half
  of the family, which has no rebuild.
- [`FromVariant`](../extraction/from_variant.md): constructing an enum from one named variant.
- [`HasBuilder`](../builder-traits/has_builder.md): incremental assembly, as against this wholesale
  conversion.
- [`#[derive(HasFields)]`](./derive_has_fields.md): generates this impl.
- [`Product!`](../../type-level/product.md), [`Sum!`](../../type-level/sum.md), and
  [`Field`](../../type-level/field.md): what a shape is made of.

The ideas behind it:

- [Extensible records](/docs/concepts/extensible-records): a struct as a product of named fields.
- [Extensible variants](/docs/concepts/extensible-variants): the enum half.

## Source

- [`from_fields.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/from_fields.rs):
  `FromFields`

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
