---
title: 'PhantomData — pass a type as an argument'
description: 'What PhantomData does in CGP code: it passes a type to a Rust function that needs no value of it, and lets a struct have a parameter without a field.'
sidebar_label: 'PhantomData'
sidebar_position: 4
slug: /reference/types/phantom_data
---

# `PhantomData`

`PhantomData` is a type of Rust's standard library. In [Context-Generic Programming (CGP)](/docs/),
it passes a type to a function that needs no value of it, such as the [name of a field](./index.md):

```rust
use cgp::core::field::traits::HasField;
use cgp::prelude::*;

#[derive(HasField)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub fn print_name(person: &Person) {
    println!("{}", person.get_field(PhantomData::<Symbol!("name")>));
}
```

`PhantomData::<T>` is a value without data, and its type holds the `T`. So the compiler knows which
field `get_field` should read. An [`#[implicit]`](../fields/implicit.md) argument writes this call
for you.

## Forms

It is in the prelude, and has two uses:

- **As an argument,** it says which type is meant. Besides the tag of a field, this can be the code
  of a [handler](../handlers/index.md), as in `app.compute(PhantomData::<Double>, 5)`.
- **As a field,** it lets a struct have a parameter that no other field uses. Rust refuses such a
  parameter otherwise:

  ```rust
  pub struct ReadField<Tag>(pub PhantomData<Tag>);
  ```

[`#[cgp_impl]`](../components/cgp_impl.md) writes this field with `new`. Several parameters
stand in a tuple, as `PhantomData<(A, B)>`, and a lifetime as [`Life<'a>`](./life.md). Without
parameters, the struct has no field.

A `PhantomData` takes no space in the running program. The [standard
library](https://doc.rust-lang.org/std/marker/struct.PhantomData.html) says how one affects `Send`
and lifetimes.

## Errors

**A `PhantomData` whose type is open** fails with `E0283` or `E0284`, `type annotations needed`. In
`person.get_field(PhantomData)`, the struct has two fields, and nothing says which one you mean.
Write the tag, as above.

**A parameter without a field** fails with `E0392`:

```text
error[E0392]: type parameter `Tag` is never used
```

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
