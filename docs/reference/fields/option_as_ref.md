---
title: 'OptionAsRef — borrow inside an Option'
description: 'The bound that an #[implicit] argument of the type Option<&str> puts on its field, so that a CGP context can store any optional string type.'
sidebar_label: 'OptionAsRef'
sidebar_position: 18
slug: /reference/traits/field-access/option_as_ref
---

# `OptionAsRef`

`OptionAsRef<T>` borrows the value in an `Option` as a `&T`. In [Context-Generic Programming
(CGP)](/docs/), an [`#[implicit]`](./implicit.md) argument of the type `Option<&str>` puts this
bound on its [field](./index.md). You meet it in an expansion or an error.

```rust
#[cgp_fn]
pub fn describe(&self, #[implicit] nickname: Option<&str>) -> String {
    match nickname {
        Some(name) => format!("also known as {name}"),
        None => "without a nickname".to_owned(),
    }
}
```

The field can be an `Option<String>`, an `Option<Box<str>>`, or an `Option` of any other type with
`AsRef<str>`.

## Forms

```rust
pub trait OptionAsRef<T: ?Sized> {
    fn option_as_ref(&self) -> Option<&T>;
}
```

CGP implements it for every `Option<U>` where `U` has `AsRef<T>`. An `Option<String>` itself has no
`AsRef<str>`, which is why the trait exists. Import it from `cgp::core::field::traits` to write the
bound by hand, as `T: HasField<Symbol!("nickname"), Value: OptionAsRef<str>>`.

A [getter trait](./cgp_auto_getter.md#return-types) that returns `Option<&str>` does not use it, and
reads only an `Option<String>`.

Source:
[`option_as_ref.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/option_as_ref.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
