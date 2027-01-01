---
title: 'FinalizeExtract — end a complete match'
description: 'End a match on a Rust enum whose variants are all ruled out, without a wildcard arm: a method that returns any type, since it can never be called.'
sidebar_label: 'FinalizeExtract'
sidebar_position: 6
slug: /reference/traits/variant/finalize_extract
---

# `FinalizeExtract`

`finalize_extract` ends a [match by variants](./index.md) when no variant is left, in
[Context-Generic Programming (CGP)](/docs/). It stands in the last arm, in place of an
`unreachable!()`:

```rust
use cgp::core::field::traits::{ExtractField, FinalizeExtract, HasExtractor};
use cgp::prelude::*;

#[derive(ExtractField)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn summary(download: Download) -> String {
    match download.to_extractor().extract_field(PhantomData::<Symbol!("Done")>) {
        Ok(bytes) => format!("{bytes} bytes"),
        Err(rest) => match rest.extract_field(PhantomData::<Symbol!("Failed")>) {
            Ok(message) => message,
            Err(rest) => rest.finalize_extract(),
        },
    }
}
```

On the result of the last `extract_field`,
[`finalize_extract_result`](./finalize_extract_result.md) does the same in one call.

## Forms

```rust
pub trait FinalizeExtract {
    fn finalize_extract<T>(self) -> T;
}
```

Import the trait from `cgp::core::field::traits`. The method can return any type, because the
program never gets to the call. These types have the trait, and none of them has a value:

- An extractor, owned or borrowed, with every variant ruled out.
- [`Void`](../../type-level/void.md), which ends the shape of an enum.
- `core::convert::Infallible`.

**Code that names the enum can leave the last arm out.** rustc sees that the rest has no value, and
accepts `let Ok(message) = rest.extract_field(..);`. Generic code needs the trait as a bound, since
rustc does not know the type of the rest there.

## Errors

**A variant that is left out** is an `E0599`, which says that there is no method `finalize_extract`.
The label under the call has the type of the rest, such as `__PartialDownload<IsVoid, IsPresent>`.
Each `IsPresent` stands for a variant that is missing, and [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) gives [their names](./index.md#rules-for-the-group).

Source:
[`extract_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/extract_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
