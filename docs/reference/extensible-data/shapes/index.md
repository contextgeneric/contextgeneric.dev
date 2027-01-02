---
title: 'Derives and shapes of structs and enums'
description: 'Describe a Rust struct or enum to generic code as a list of its fields or variants: the derives, the traits they implement, and Struct! and Enum!.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Derives and shapes

These derives of [Context-Generic Programming (CGP)](/docs/) describe a struct or an enum to code
that does not know it. With them, one function can print the fields of any struct.

## Example

`describe` goes through the fields of a value, and writes each name with its value. The derive goes
on the struct:

```rust
use core::fmt::Display;

use cgp::core::field::traits::ToFieldsRef;
use cgp::core::field::types::{Cons, Field, Nil};
use cgp::prelude::*;

#[derive(HasFields)]
pub struct Config {
    pub host: String,
    pub port: u16,
}

pub fn describe<'a, T>(value: &'a T) -> String
where
    T: ToFieldsRef,
    T::FieldsRef<'a>: DescribeEntries,
{
    value.to_fields_ref().describe_entries()
}

pub trait DescribeEntries {
    fn describe_entries(&self) -> String;
}

impl DescribeEntries for Nil {
    fn describe_entries(&self) -> String {
        String::new()
    }
}

impl<Tag, Value, Rest> DescribeEntries for Cons<Field<Tag, Value>, Rest>
where
    Tag: Default + Display,
    Value: Display,
    Rest: DescribeEntries,
{
    fn describe_entries(&self) -> String {
        let Cons(field, rest) = self;

        format!("{}={};{}", Tag::default(), field.value, rest.describe_entries())
    }
}
```

For a `Config` with the host `a` and the port 80, `describe` returns `host=a;port=80;`. It works for
every other struct with the derive whose fields can be printed.

## The shape of a type

The shape of `Config` is a type that lists its fields. It can be written in two ways:

```rust
// As the body of a struct
Struct! { host: String, port: u16 }

// As a list, which is the same type
Product![Field<Symbol!("host"), String>, Field<Symbol!("port"), u16>]
```

An enum has a list of its variants, of which a value holds one. [`Enum!`](./enum.md) writes it as
the body of an enum. [Type-level names and lists](../../type-level/index.md) shows how rustc prints
these types.

## Partial types

A shape describes a whole value. To build a struct field by field, and to match an enum variant by
variant, the derives write one more type. For a struct `Person`, it is `__PartialPerson`, a copy of
the struct that says for each field whether it is set. Your code does not name this type. You meet
it in errors, and the [builder traits](../builder-traits/index.md) and
[extraction](../extraction/index.md) work on it.

[Extensible records](/docs/concepts/extensible-records) explains what the two views make possible.

## When to use it

Derive `CgpData` when a program builds the type with [builder
functions](../builder-functions/index.md), or casts it. For one need alone, a smaller derive
generates less code:

| You need | Derive |
| --- | --- |
| Builder functions, casts, or several of the rows below | [`CgpData`](./derive_cgp_data.md) |
| The same, with a name that says "struct" or "enum" | [`CgpRecord`](./derive_cgp_record.md) or [`CgpVariant`](./derive_cgp_variant.md) |
| A walk over all fields or variants | [`HasFields`](./derive_has_fields.md) |
| A struct that is only built | [`BuildField`](./derive_build_field.md) |
| An enum that is only matched | [`ExtractField`](./derive_extract_field.md) |
| An enum that is only the target of a cast | [`FromVariant`](./derive_from_variant.md) |
| One field at a time, as for `#[implicit]` | [`HasField`](../../fields/derive_has_field.md) |

In a bound, ask for the trait that the code uses. `ToFieldsRef` is enough to read a value, and
`ToFields` would make each caller give it away or clone it.

## Rules for the group

- **Imports:** the derives, `Struct!`, and `Enum!` are in the prelude. The traits, such as
  `HasFields` and `ToFields`, come from `cgp::core::field::traits`.
- **The derives take no arguments,** and keep the generic parameters and the `where` clause of the
  type.
- **Derive each part once.** `CgpData` includes the other derives, so
  `#[derive(CgpData, HasField)]` fails with `E0119`.
- **The order of the fields counts.** Two structs with the same fields in another order have
  different shapes.
- **Two names differ by one letter.** `HasField` reads one field, and `HasFields` describes the
  whole type.

## The constructs

The derives go on your types:

| Construct | What it does |
| --- | --- |
| [`#[derive(CgpData)]`](./derive_cgp_data.md) | Gives a struct or an enum everything below |
| [`#[derive(CgpRecord)]`](./derive_cgp_record.md) | The same, for a struct alone |
| [`#[derive(CgpVariant)]`](./derive_cgp_variant.md) | The same, for an enum alone |
| [`#[derive(HasFields)]`](./derive_has_fields.md) | Gives a type its shape, and the conversions |
| [`#[derive(BuildField)]`](./derive_build_field.md) | Gives a struct a builder |
| [`#[derive(ExtractField)]`](./derive_extract_field.md) | Lets generic code match an enum |
| [`#[derive(FromVariant)]`](./derive_from_variant.md) | Lets generic code construct a variant |

Two macros write a shape in your code:

| Construct | What it does |
| --- | --- |
| [`Struct!`](./struct.md) | Writes the shape of a struct |
| [`Enum!`](./enum.md) | Writes the shape of an enum |

Generic code names these traits in its bounds. `#[derive(HasFields)]` implements all of them:

| Construct | What it does |
| --- | --- |
| [`HasFields`](./has_fields.md) | Names the shape of a type |
| [`HasFieldsRef`](./has_fields_ref.md) | Names the shape with borrowed values |
| [`ToFields`](./to_fields.md) | Turns a value into its shape |
| [`FromFields`](./from_fields.md) | Turns a shape into a value |
| [`ToFieldsRef`](./to_fields_ref.md) | Borrows a value as its shape |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
