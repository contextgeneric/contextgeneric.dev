---
title: 'MRef — a borrowed or an owned value'
description: 'The return type for a CGP getter that lends a stored value in one context and builds a new one in another, and how to read, build, and take it.'
sidebar_label: 'MRef'
sidebar_position: 5
slug: /reference/types/mref
---

# `MRef`

`MRef<'_, T>` holds a borrow of a `T` or a `T` itself. In [Context-Generic Programming
(CGP)](/docs/), it is for a getter whose value is a [field](./index.md) in one type, and computed in
another.

```rust
use cgp::core::field::impls::UseField;
use cgp::core::field::types::MRef;
use cgp::prelude::*;

#[cgp_getter]
pub trait HasGreeting {
    fn greeting(&self) -> MRef<'_, String>;
}

#[cgp_impl(new BuildGreeting)]
impl GreetingGetter {
    fn greeting(&self, #[implicit] name: &str) -> MRef<'_, String> {
        MRef::Owned(format!("Hello, {name}!"))
    }
}

#[derive(HasField)]
pub struct Stored {
    pub greeting: String,
}

#[derive(HasField)]
pub struct Computed {
    pub name: String,
}

delegate_components! {
    Stored {
        GreetingGetterComponent: UseField<Symbol!("greeting")>,
    }
}

delegate_components! {
    Computed {
        GreetingGetterComponent: BuildGreeting,
    }
}
```

`Stored` lends its field, and `Computed` builds a new `String`. A caller writes
`context.greeting().to_uppercase()` for both. When every type stores the value, return a `&T`.

## Forms

```rust
pub enum MRef<'a, T> {
    Ref(&'a T),
    Owned(T),
}
```

- **To read it,** use it like a `&T`. It implements `Deref` and `AsRef<T>`.
- **To build it,** write a variant, or call `.into()` on a `&T` or a `T`.
- **To take the value,** call `get_or_clone()`. It moves an owned value out, and clones a borrowed
  one.
- **`.clone()`** clones the `T` inside, and returns a `T`.
- **As an [`#[implicit]`](./implicit.md) argument** or the return type of a getter, it reads a field
  of the type `T`, and holds a borrow of it.

`T` has a size, so there is no `MRef<'_, str>`.

## Errors

**Comparing and printing.** This is an open bug. `MRef` has neither `PartialEq` nor `Debug`, so
`first == second` fails with `E0369`. Compare the values, as `*first == *second`.

Source:
[`mref.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/types/mref.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
