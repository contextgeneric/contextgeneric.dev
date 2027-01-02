---
title: 'FinalizeExtractResult — unwrap the last step'
description: 'Turn the Result of the last variant into its payload, without an unwrap: the trait also serves any Rust Result whose error cannot occur.'
sidebar_label: 'FinalizeExtractResult'
sidebar_position: 5
slug: /reference/traits/variant/finalize_extract_result
---

# `FinalizeExtractResult`

`finalize_extract_result` ends a [match by variants](./index.md), in [Context-Generic Programming
(CGP)](/docs/). It turns the result for the last variant into the payload:

```rust
use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
use cgp::prelude::*;

#[derive(ExtractField)]
pub enum Length {
    Meters(f64),
    Feet(f64),
}

pub fn meters(length: Length) -> f64 {
    match length.to_extractor().extract_field(PhantomData::<Symbol!("Meters")>) {
        Ok(meters) => meters,
        Err(rest) => {
            let feet = rest
                .extract_field(PhantomData::<Symbol!("Feet")>)
                .finalize_extract_result();

            feet * 0.3048
        }
    }
}
```

Unlike an `unwrap`, it cannot panic. With a variant left to try, the call does not compile.

## Forms

```rust
pub trait FinalizeExtractResult {
    type Output;

    fn finalize_extract_result(self) -> Self::Output;
}
```

Import the trait from `cgp::core::field::traits`. CGP implements it for every `Result<T, E>` whose
`E` has [`FinalizeExtract`](./finalize_extract.md), and `Output` is the `T`. Two more kinds of
result qualify:

- **The last [`downcast`](../casts/can_downcast_fields.md) of a chain,** when its targets cover
  every variant.
- **A result that cannot fail,** such as a `Result<T, Infallible>`:

  ```rust
  pub fn widen(port: u16) -> u32 {
      u32::try_from(port).finalize_extract_result()
  }
  ```

## Errors

**Without the import,** the call is an `E0599`:
``no method named `finalize_extract_result` found for enum `Result<T, E>` ``. The help names the
trait.

**With a variant left to try,** it is an `E0599` as well, whose text says that the method exists and
``its trait bounds were not satisfied``. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) names
[the variant](./index.md#rules-for-the-group).

Source:
[`extract_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/extract_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
