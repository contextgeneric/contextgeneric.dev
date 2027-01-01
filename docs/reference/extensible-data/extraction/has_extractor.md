---
title: 'HasExtractor — start a match by variants'
description: 'Turn a Rust enum into an extractor that gives up its payloads one variant at a time, and back: to_extractor, from_extractor, and their bounds.'
sidebar_label: 'HasExtractor'
sidebar_position: 1
slug: /reference/traits/variant/has_extractor
---

# `HasExtractor`

`to_extractor` starts a [match by variants](./index.md) that moves the payloads out, in
[Context-Generic Programming (CGP)](/docs/). This function takes the message out of any enum that
can be `Failed`:

```rust
use cgp::core::field::traits::{ExtractField, HasExtractor};
use cgp::prelude::*;

pub fn into_message<Event>(event: Event) -> Option<String>
where
    Event: HasExtractor<Extractor: ExtractField<Symbol!("Failed"), Value = String>>,
{
    event.to_extractor().extract_field(PhantomData).ok()
}
```

To read a payload, [`extractor_ref`](./has_extractor_ref.md) is enough, and the caller keeps its
value.

## Forms

```rust
pub trait HasExtractor {
    type Extractor;

    fn to_extractor(self) -> Self::Extractor;
    fn from_extractor(extractor: Self::Extractor) -> Self;
}
```

Import the trait from `cgp::core::field::traits`.
[`#[derive(ExtractField)]`](../shapes/derive_extract_field.md) implements it.

- **`Extractor`** is a generated copy of the enum, with every variant still possible.
- **`from_extractor`** turns it back into the enum. It does not take the rest of a match, in which a
  variant is ruled out. To get an enum from a rest, use
  [`downcast_fields`](../casts/can_downcast_fields.md).

An extractor has none of the methods and derives of its enum. Generic code that holds one can name
the type of the enum through [`PartialData`](../builder-traits/partial_data.md).

Source:
[`extract_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/extract_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
