---
title: 'StaticString — the text of a name'
description: 'Get the name of a field or variant as a &''static str in generic Rust code, from the type with which CGP stands for it.'
sidebar_label: 'StaticString'
sidebar_position: 13
slug: /reference/traits/formatting/static_string
---

# `StaticString`

`StaticString` gives the text of a [name as a type](./index.md). Generic code of [Context-Generic
Programming (CGP)](/docs/) needs it to name a field in a message, for example:

```rust
use cgp::core::field::traits::StaticString;
use cgp::prelude::*;

pub fn missing_field<Tag>(_tag: PhantomData<Tag>) -> String
where
    Tag: StaticString,
{
    format!("missing field `{}`", Tag::VALUE)
}
```

``missing_field(PhantomData::<Symbol!("height")>)`` returns ``"missing field `height`"``.

## Forms

```rust
pub trait StaticString {
    const VALUE: &'static str;
}
```

The trait comes from `cgp::core::field::traits`. `VALUE` is a constant, so it costs nothing while
the program runs. Every [`Symbol!`](./symbol.md) has one, and [`Nil`](./nil.md) has the empty
string.

An [`Index`](./index_type.md) has none. For a tag that can be a name or a position, ask for
`Display`, which both have:

```rust
use core::fmt::Display;

pub fn tag_text<Tag>() -> String
where
    Tag: Default + Display,
{
    Tag::default().to_string()
}
```

## Errors

**A name with more than 121 characters** has no `VALUE`, because of Rust's limit on the depth of a
type. `cargo check` can pass, and `cargo build` then fails with `E0080`. Raise the `recursion_limit`
of the crate.

Source:
[`static_string.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/static_string.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
