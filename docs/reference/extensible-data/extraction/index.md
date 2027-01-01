---
title: 'Match an enum one variant at a time'
description: 'Traits that take one variant out of a Rust enum, or build one, in code that does not know the enum: ExtractField, HasExtractor, and FromVariant.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Extraction

These traits of [Context-Generic Programming (CGP)](/docs/) match an enum one variant at a time. A
function can handle a single variant of any enum that has it, and leave the others to its caller.

## Example

`bail` ends with an error when an event is `Failed`. It works for every enum with a variant of this
name that holds a `String`:

```rust
use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
use cgp::prelude::*;

pub fn bail<Partial>(partial: Partial) -> Result<Partial::Remainder, String>
where
    Partial: ExtractField<Symbol!("Failed"), Value = String>,
{
    match partial.extract_field(PhantomData) {
        Ok(message) => Err(message),
        Err(rest) => Ok(rest),
    }
}

#[derive(ExtractField)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn bytes(download: Download) -> Result<u64, String> {
    let bytes = bail(download.to_extractor())?
        .extract_field(PhantomData::<Symbol!("Done")>)
        .finalize_extract_result();

    Ok(bytes)
}
```

After `bail`, the `download` can only be `Done`. So `bytes` needs no arm for a failure, and no
`unreachable!()`.

## The rest of a match

`to_extractor` returns the same value as an **extractor**, whose type has a marker for each variant.
Each `extract_field` asks for one variant. It returns the payload, or the rest of the match. The
type of the rest rules that variant out:

| After | `Done` | `Failed` |
| --- | --- | --- |
| `download.to_extractor()` | `IsPresent` | `IsPresent` |
| `bail(..)?` | `IsPresent` | `IsVoid` |
| The `Err` of `.extract_field(..)` for `Done` | `IsVoid` | `IsVoid` |

No value has the last type, and `finalize_extract_result` exists only for such a rest. When
`Download` gets a third variant, `bytes` stops compiling until it handles it. [Extensible
variants](/docs/concepts/extensible-variants) explains the idea.

## When to use it

For an enum that the code knows, write a `match`. It is shorter, and the compiler checks it in the
same way. Most code over unknown enums does not call these traits either:

| You want to | Use |
| --- | --- |
| Give each variant a handler of its own | [`UseDispatch`](../../enum-dispatch/index.md) |
| Turn a value of one enum into another | The [casts](../casts/index.md) |
| Handle one variant of any enum that has it | [`ExtractField`](./extract_field.md) |
| Build one variant of any enum that has it | [`FromVariant`](./from_variant.md) |
| Ask whether a value is one variant of a known enum | `matches!` |

An enum can be taken apart in three ways. Use the first one that is enough:

| Start | You get | The enum |
| --- | --- | --- |
| [`extractor_ref()`](./has_extractor_ref.md) | `&T` | stays |
| [`extractor_mut()`](./has_extractor_mut.md) | `&mut T` | stays, and can change |
| [`to_extractor()`](./has_extractor.md) | `T` | is used up |

## Rules for the group

- **Imports:** the traits come from `cgp::core::field::traits`, and the derives are in the prelude.
  [`#[derive(ExtractField)]`](../shapes/derive_extract_field.md) is enough to take an enum apart,
  [`#[derive(FromVariant)]`](../shapes/derive_from_variant.md) to build one, and
  [`#[derive(CgpData)]`](../shapes/derive_cgp_data.md) includes both.
- **A variant holds [one unnamed field or none](../shapes/derive_cgp_data.md#variants).** The
  payload of an empty variant is [`Nil`](../../type-level/nil.md).
- **The variants can be tried in any order,** and each one once.
- **The rest has none of your derives.** To compare or print a result, call `.ok()` first.
- **[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the variant** where rustc prints the
  types. For a `Job` with the variants `Queued`, `Running`, and `Failed`:

  | The call | The error |
  | --- | --- |
  | The end of the match, after `Queued` alone | ``variants `Running` and `Failed` of `Job` are not extracted`` |
  | A second `extract_field` for `Queued` | ``variant `Queued` of `Job` is already extracted`` |
  | `extract_field` for `Lost` | ``missing variant `Lost` on `Job` `` |

## The constructs

These take an enum apart:

| Construct | What it does |
| --- | --- |
| [`HasExtractor`](./has_extractor.md) | Starts from a value, and uses it up |
| [`HasExtractorRef`](./has_extractor_ref.md) | Starts from a borrowed value |
| [`HasExtractorMut`](./has_extractor_mut.md) | Starts from a mutably borrowed value |
| [`ExtractField`](./extract_field.md) | Asks for one variant |
| [`FinalizeExtractResult`](./finalize_extract_result.md) | Ends the match on the last result |
| [`FinalizeExtract`](./finalize_extract.md) | Ends the match on a rest without a value |

One builds an enum:

| Construct | What it does |
| --- | --- |
| [`FromVariant`](./from_variant.md) | Constructs a variant by its name |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
