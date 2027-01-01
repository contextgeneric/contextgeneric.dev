---
title: 'HasField — a bound on one field'
description: 'The trait that lends a field of a CGP context by its name. Derives and macros write it, and it also reads through a Box, an Arc, or a lock guard.'
sidebar_label: 'HasField'
sidebar_position: 12
slug: /reference/traits/field-access/has_field
---

# `HasField`

`HasField<Tag>` lends the [field](./index.md) that `Tag` names. It is the bound behind every read of
a field in [Context-Generic Programming (CGP)](/docs/).
[`#[derive(HasField)]`](./derive_has_field.md) implements it, and [`#[implicit]`](./implicit.md)
arguments and getter traits ask for it. You write it yourself mainly in a plain generic function.

```rust
use cgp::core::field::traits::HasField;
use cgp::prelude::*;

fn print_name<T>(value: &T)
where
    T: HasField<Symbol!("name"), Value = String>,
{
    println!("{}", value.get_field(PhantomData::<Symbol!("name")>));
}
```

## Forms

```rust
pub trait HasField<Tag> {
    type Value;

    fn get_field(&self, _tag: PhantomData<Tag>) -> &Self::Value;
}
```

- **`Tag`** is [`Symbol!("name")`](../type-level/symbol.md) for a named field, and
  [`Index<0>`](../type-level/index_type.md) for a field of a tuple struct.
- **`Value`** is the type of the field. Fix it in the bound, or leave it open.
- **The argument** has no value, and only says which field is meant. Where a single bound names the
  field, `get_field(PhantomData)` is enough.

The derive is in the prelude. The trait comes from `cgp::core::field::traits`. To write to a field,
use [`HasFieldMut`](./has_field_mut.md).

### Reading through a pointer {#reading-through-a-pointer}

A type with `Deref` has every field of its target. So a `Box<Person>`, an `Arc<Person>`, and a lock
guard have the fields of `Person`. A wrapper of your own with a `Deref` to `Person` has them too. It
cannot derive a field with the [same name](./derive_has_field.md#errors) then.

## Errors

**A name that does not match.** The compiler prints both names as lists of characters:

```text
error[E0277]: the trait bound `Person: cgp::macro_prelude::HasField<cgp::macro_prelude::Symbol<10, cgp::macro_prelude::Chars<'f', cgp::macro_prelude::Chars<'i', ..
```

The number is the length of the name that the code asks for, and the `Chars` spell it. For a struct
with a single field, the error is `E0308` and compares the lengths or two characters, as in
``expected `4`, found `5` ``. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) prints the name.

**A field of a field.** In a provider, `self.get_field(..).get_field(..)` fails with `E0311`,
``the parameter type `Config` may not live long enough``, when the type between is a parameter. Use
two [`#[implicit]`](./implicit.md#a-field-of-another-argument) arguments,
[`ChainGetters`](./chain_getters.md), or [`FieldMapper`](./field_mapper.md).

Source:
[`has_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/has_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
