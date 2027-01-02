---
title: 'ExtractField — ask an enum for one variant'
description: 'Take the payload of a named variant out of a Rust enum, or get a value that can no longer be that variant: the method, the bound, and its errors.'
sidebar_label: 'ExtractField'
sidebar_position: 4
slug: /reference/traits/variant/extract_field
---

# `ExtractField`

`extract_field` asks an [extractor](./index.md) for one variant, in [Context-Generic Programming
(CGP)](/docs/). Its argument names the variant:

```rust
use cgp::core::field::traits::{ExtractField, HasExtractor};
use cgp::prelude::*;

#[derive(ExtractField)]
pub enum Job {
    Queued,
    Running(u8),
    Failed(String),
}

pub fn progress(job: Job) -> u8 {
    match job.to_extractor().extract_field(PhantomData::<Symbol!("Running")>) {
        Ok(percent) => percent,
        Err(_rest) => 0,
    }
}
```

The `_rest` is a job that is not running. To go on with it, ask for the next variant, as the
[group page](./index.md) shows.

## Forms

```rust
pub trait ExtractField<Tag> {
    type Value;
    type Remainder;

    fn extract_field(self, _tag: PhantomData<Tag>) -> Result<Self::Value, Self::Remainder>;
}
```

Import the trait from `cgp::core::field::traits`. `Tag` is the
[`Symbol!`](../../type-level/symbol.md) of the variant's name, `Value` the payload, and `Remainder`
the type without the variant.

**The extractor has the trait,** and the enum does not. A function can take either, and its bound
differs:

| The function takes | Its bound for an owned payload |
| --- | --- |
| An extractor, as `bail` does | `Partial: ExtractField<Symbol!("Failed"), Value = String>` |
| The enum | `Event: HasExtractor<Extractor: ExtractField<Symbol!("Failed"), Value = String>>` |

With such a bound, `extract_field(PhantomData)` is enough, because the bound has the name already.
For borrowed payloads, `Value` is a `&'a String`, as [`HasExtractorRef`](./has_extractor_ref.md)
shows.

[`#[derive(ExtractField)]`](../shapes/derive_extract_field.md#expansion) writes one impl for each
variant, and shows it.

## Errors

**The same variant a second time** gives a misleading message when one variant is left. Here `Done`
is tried twice on the `Download` of the [group page](./index.md#example), which has two variants:

```rust
pub fn twice(download: Download) {
    if let Err(rest) = download.to_extractor().extract_field(PhantomData::<Symbol!("Done")>) {
        let _ = rest.extract_field(PhantomData::<Symbol!("Done")>);
    }
}
```

rustc then expects the tag of `Failed`. It reports an `E0308` that compares the lengths of the two
names: ``expected `6`, found `4` ``. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) says what is
wrong:

```text
error[E0308]: [CGP-E050] variant `Done` of `Download` is already extracted
```

**`assert_eq!` or `unwrap` on the result** does not compile, even when the enum has `Debug` and
`PartialEq`. The rest has neither. Use `.ok()` or a `match`.

Source:
[`extract_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/extract_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
