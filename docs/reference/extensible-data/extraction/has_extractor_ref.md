---
title: 'HasExtractorRef — match a borrowed enum'
description: 'Read the payload of a named variant of a Rust enum that stays where it is: extractor_ref, the lifetime in its bound, and a limit on that bound.'
sidebar_label: 'HasExtractorRef'
sidebar_position: 2
slug: /reference/traits/variant/has_extractor_ref
---

# `HasExtractorRef`

`extractor_ref` starts a [match by variants](./index.md) on a borrowed enum, in [Context-Generic
Programming (CGP)](/docs/). The payloads are references, and the enum stays as it is:

```rust
use cgp::core::field::traits::{ExtractField, HasExtractorRef};
use cgp::prelude::*;

pub fn message<'a, Event>(event: &'a Event) -> Option<&'a str>
where
    Event: HasExtractorRef,
    Event::ExtractorRef<'a>: ExtractField<Symbol!("Failed"), Value = &'a String>,
{
    event
        .extractor_ref()
        .extract_field(PhantomData)
        .ok()
        .map(String::as_str)
}
```

## Forms

```rust
pub trait HasExtractorRef {
    type ExtractorRef<'a>
    where
        Self: 'a;

    fn extractor_ref(&self) -> Self::ExtractorRef<'_>;
}
```

Import the trait from `cgp::core::field::traits`.
[`#[derive(ExtractField)]`](../shapes/derive_extract_field.md) implements it.

[`extract_field`](./extract_field.md) and the [end of the match](./finalize_extract_result.md) work
as for an owned value. The payload of an empty variant is a `&Nil`.

The borrowed extractor is another type than the owned one. Code for both takes the extractor as a
parameter, with a bound on `ExtractField`.

## Errors

**Use one lifetime in the bound, as `'a` above.** A bound for every lifetime also compiles:

```rust
pub fn is_number<T>(token: &T) -> bool
where
    T: HasExtractorRef,
    for<'a> T::ExtractorRef<'a>: ExtractField<Symbol!("Number")>,
{
    token.extractor_ref().extract_field(PhantomData).is_ok()
}
```

But it refuses an enum that borrows something itself, unless the borrow is `'static`. For
`enum Token<'a> { Word(&'a str), Number(u64) }` with a borrowed word, the call fails with `E0521` or
`E0597`, whose note names the `'static`. `HasFieldsRef` has [the same
limit](../shapes/has_fields_ref.md).

Source:
[`extract_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/extract_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
