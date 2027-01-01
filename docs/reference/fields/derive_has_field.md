---
title: '#[derive(HasField)] — fields by name'
description: 'Make the fields of a struct available to generic CGP code: the derive, the names of its fields, tuple structs, and structs that implement Deref.'
sidebar_label: '#[derive(HasField)]'
sidebar_position: 2
slug: /reference/derives/derive_has_field
---

# `#[derive(HasField)]`

`#[derive(HasField)]` lets code in [Context-Generic Programming (CGP)](/docs/) [read each
field](./index.md) of a struct by its name.

```rust
use cgp::prelude::*;

#[derive(HasField)]
pub struct Person {
    pub name: String,
    pub age: u8,
}
```

A function with `#[implicit] name: &str` now works on a `Person`.

## Forms

The derive takes no arguments, and stands on a struct. All fields are included, also private ones.

| Struct | The name of a field |
| --- | --- |
| `struct Person { name: String }` | [`Symbol!("name")`](../type-level/symbol.md) |
| `struct Entry { r#type: String }` | `Symbol!("type")`, without the `r#` |
| `struct Point(f64, f64)` | [`Index<0>`](../type-level/index_type.md) and `Index<1>` |
| `struct App;` | It has no fields, and gets no impls |

Parameters, lifetimes, and the `where` clause of the struct are kept. An enum fails with
``expected `struct` ``. For an enum, or for all fields of a struct at once, use
[`#[derive(HasFields)]`](../extensible-data/shapes/derive_has_fields.md), with an `s`.

## Expansion

Each field gives two impls, here for `name`:

```rust
impl HasField<Symbol!("name")> for Person {
    type Value = String;

    fn get_field(&self, key: PhantomData<Symbol!("name")>) -> &Self::Value {
        &self.name
    }
}

impl HasFieldMut<Symbol!("name")> for Person {
    fn get_field_mut(&mut self, key: PhantomData<Symbol!("name")>) -> &mut Self::Value {
        &mut self.name
    }
}
```

The derive has no option for a field that can only be read.

## Errors

**A struct that implements `Deref`.** It has [all fields of its
target](./has_field.md#reading-through-a-pointer) already. A field of the same name then has two
impls:

```text
error[E0119]: conflicting implementations of trait `cgp::macro_prelude::HasField<Symbol<4, cgp::macro_prelude::Chars<'n', cgp::macro_prelude::Chars<'a', cgp::macro_prelude::Chars<'m', cgp::macro_prelude::Chars<'e', Nil>>>>>>` for type `Outer`
```

Rename the field. For a target from another crate, such as `String` or `Vec<u8>`, the error comes
for every field, because that crate could add impls later. A `String` inside can be made available
with `type Target = str` instead.

**A private type in a public struct** fails with `E0446`, since the impl shows the type of each
field. Make the type `pub` in a private module, or the struct less visible.

**A constant with the name `key`.** This is an open bug. With `const key: u8 = 1;` in the same
module, the derive fails with `E0308`. Rename the constant.

Source:
[`derive_has_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/cgp_data/derive_has_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
