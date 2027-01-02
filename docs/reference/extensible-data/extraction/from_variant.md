---
title: 'FromVariant — build a variant by its name'
description: 'Construct a variant of a Rust enum that the code does not know, by the name of the variant: the trait, its bound, and the tag that a call needs.'
sidebar_label: 'FromVariant'
sidebar_position: 7
slug: /reference/traits/variant/from_variant
---

# `FromVariant`

`FromVariant` constructs a variant by its name, in code that does not know the enum. It is the
opposite of [extraction](./index.md) in [Context-Generic Programming (CGP)](/docs/). `fail` returns
any enum whose variant `Failed` holds a `String`:

```rust
use cgp::core::field::traits::FromVariant;
use cgp::prelude::*;

pub fn fail<Event>(message: &str) -> Event
where
    Event: FromVariant<Symbol!("Failed"), Value = String>,
{
    Event::from_variant(PhantomData, message.to_owned())
}

#[derive(FromVariant)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn lost_connection() -> Download {
    fail("connection lost")
}
```

## Forms

```rust
pub trait FromVariant<Tag> {
    type Value;

    fn from_variant(_tag: PhantomData<Tag>, value: Self::Value) -> Self;
}
```

Import the trait from `cgp::core::field::traits`. `Tag` is the
[`Symbol!`](../../type-level/symbol.md) of the variant's name, and `Value` its payload, which is
[`Nil`](../../type-level/nil.md) for an empty variant.
[`#[derive(FromVariant)]`](../shapes/derive_from_variant.md) writes one impl for each variant.

The variant can be a parameter too. `Enum::Value` is then the payload of the variant that the caller
chooses, as in `build::<Download, Symbol!("Done")>(1)`:

```rust
pub fn build<Enum, Tag>(value: Enum::Value) -> Enum
where
    Enum: FromVariant<Tag>,
{
    Enum::from_variant(PhantomData, value)
}
```

To turn a whole enum into a larger one, use an [upcast](../casts/can_upcast.md).

## Errors

**rustc does not find the variant by the payload.** Without a bound that names it, as in `fail`, a
bare `PhantomData` is not enough for an enum with two variants or more:

```rust
pub fn done(bytes: u64) -> Download {
    Download::from_variant(PhantomData, bytes)
}
```

The error is an `E0283`, `type annotations needed`. Write `PhantomData::<Symbol!("Done")>`.

**The name has to match exactly.** For `Symbol!("failed")`, [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) reports ``missing variant `failed` on `Download` ``, and
names the similar `Failed`.

Source:
[`from_variant.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/from_variant.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
