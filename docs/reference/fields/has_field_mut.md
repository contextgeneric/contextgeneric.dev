---
title: 'HasFieldMut — write to a field'
description: 'The trait that lends a field of a CGP context mutably. #[derive(HasField)] implements it for every field, beside HasField.'
sidebar_label: 'HasFieldMut'
sidebar_position: 13
slug: /reference/traits/field-access/has_field_mut
---

# `HasFieldMut`

`HasFieldMut<Tag>` lends a [field](./index.md) mutably, in [Context-Generic Programming
(CGP)](/docs/). [`#[derive(HasField)]`](./derive_has_field.md) implements it for each field.

```rust
use cgp::core::field::traits::HasFieldMut;
use cgp::prelude::*;

fn reset<T>(value: &mut T)
where
    T: HasFieldMut<Symbol!("count"), Value = u64> + HasFieldMut<Symbol!("total"), Value = u64>,
{
    *value.get_field_mut(PhantomData::<Symbol!("count")>) = 0;
    *value.get_field_mut(PhantomData::<Symbol!("total")>) = 0;
}
```

For one field, an argument `#[implicit] count: &mut u64` is shorter. A function can have only one
such argument, so the bound serves a body that writes to several fields, one after the other.

## Forms

```rust
pub trait HasFieldMut<Tag>: HasField<Tag> {
    fn get_field_mut(&mut self, tag: PhantomData<Tag>) -> &mut Self::Value;
}
```

It comes from `cgp::core::field::traits`, and includes [`HasField`](./has_field.md) for the same
field. It [reads through a pointer](./has_field.md#reading-through-a-pointer) with `DerefMut`, such
as a `Box` or a lock guard.

## Errors

**A pointer to a type with a borrow.** This is an open bug. For a struct such as `Request<'a>`, a
`&mut Box<Request>` does not implement `HasFieldMut`, although it implements `HasField`. The error
is about a lifetime, such as `E0597` or `E0521` at the caller, or `E0310` in generic code. Pass the
value behind the pointer, as `reset(&mut *request)`.

Source:
[`has_field_mut.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/has_field_mut.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
