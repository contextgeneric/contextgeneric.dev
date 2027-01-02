---
title: '#[derive(HasFields)] — the shape of a type'
description: 'Give a Rust struct or enum a type that lists all its fields or variants, and the conversions to it and back, for serializers and other generic code.'
sidebar_label: '#[derive(HasFields)]'
sidebar_position: 4
slug: /reference/derives/derive_has_fields
---

# `#[derive(HasFields)]`

`#[derive(HasFields)]` gives a struct or an enum its [shape](./index.md#the-shape-of-a-type), a type
that lists every field or variant. Code in [Context-Generic Programming (CGP)](/docs/) can then go
through the fields of a type that it does not know.

```rust
use cgp::core::field::traits::HasFields;
use cgp::prelude::*;

#[derive(HasFields)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub type PersonFields = <Person as HasFields>::Fields;
```

`PersonFields` is the type `Struct! { name: String, age: u8 }`. The derive also writes the
conversions between a `Person` and this type.

## Forms

The derive takes no arguments, and goes on any struct or enum. A union is refused. The type may have
generic parameters, lifetimes, and a `where` clause.

### Structs

A struct has a [list](../../type-level/product.md) with one [`Field`](../../type-level/field.md) for
each of its fields, in the order of the definition:

| Struct | Shape |
| --- | --- |
| `struct A { x: u8, y: u16 }` | `Product![Field<Symbol!("x"), u8>, Field<Symbol!("y"), u16>]` |
| `struct A(u8, u16);` | `Product![Field<Index<0>, u8>, Field<Index<1>, u16>]` |
| `struct A(u8);` | `Product![Field<Index<0>, u8>]` |
| `struct A;`, `struct A();`, `struct A {}` | `Nil` |

### Enums

An enum has a [choice](../../type-level/sum.md) with one `Field` for each variant. The name of the
variant is its tag, and its value is what the variant holds:

| Variant | Value |
| --- | --- |
| `V(u8)` | `u8` |
| `V(u8, u16)` | `Product![Field<Index<0>, u8>, Field<Index<1>, u16>]` |
| `V { x: u8 }` | `Product![Field<Symbol!("x"), u8>]` |
| `V`, `V()`, `V {}` | `Nil` |

An enum without variants has the shape `Void`.

One unnamed field is therefore a list in a struct, and a bare type in a variant. The other derives
for enums refuse a variant with [several fields or with named
ones](./derive_cgp_data.md#variants). This one takes them all.

## Expansion

For `Person`, the derive writes an impl of each of the five traits:

```rust
impl HasFields for Person {
    type Fields = Struct! { name: String, age: u8 };
}

impl HasFieldsRef for Person {
    type FieldsRef<'__a> = Struct! { name: &'__a String, age: &'__a u8 }
    where
        Self: '__a;
}

impl ToFields for Person {
    fn to_fields(self) -> Self::Fields {
        Cons(
            Field { value: self.name, phantom: PhantomData },
            Cons(Field { value: self.age, phantom: PhantomData }, Nil),
        )
    }
}

impl FromFields for Person {
    fn from_fields(Cons(__field_0__, Cons(__field_1__, Nil)): Self::Fields) -> Self {
        Self {
            name: __field_0__.value,
            age: __field_1__.value,
        }
    }
}

impl ToFieldsRef for Person {
    fn to_fields_ref<'__a>(&'__a self) -> Self::FieldsRef<'__a>
    where
        Self: '__a,
    {
        Cons(
            Field { value: &self.name, phantom: PhantomData },
            Cons(Field { value: &self.age, phantom: PhantomData }, Nil),
        )
    }
}
```

An enum gets the same five, whose conversions are a `match` on the variants.

## Errors

Most of these types break a rule of Rust. The message names the rule, and does not mention the
derive:

| In your type | Error | What to do |
| --- | --- | --- |
| A `Drop` impl, and a field that is not `Copy` | `E0509` | Move the resource into a type of its own |
| A private type in a field of a `pub` type | `E0446` | Make it `pub` in a private module |
| A last field without a size, such as `[u8]` | `E0277` | Put it into a `Box` |
| `#[repr(packed)]` | `E0793` | Describe a struct without it |
| A lifetime with the name `'__a` | `E0496` | Rename the lifetime |
| More than about 120 fields or variants | `E0320` | [Raise the limit](./derive_cgp_data.md#wide-types) |

A type with `#[deprecated]` warns at its own derive.

Source:
[`derive_has_fields/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_data/derive_has_fields)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
