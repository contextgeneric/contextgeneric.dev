---
title: 'HasExtractorMut — change a variant in place'
description: 'Change the payload of a named variant of a Rust enum without moving the enum, in code that does not know it: extractor_mut and its bound.'
sidebar_label: 'HasExtractorMut'
sidebar_position: 3
slug: /reference/traits/variant/has_extractor_mut
---

# `HasExtractorMut`

`extractor_mut` starts a [match by variants](./index.md) whose payloads can be changed in place, in
[Context-Generic Programming (CGP)](/docs/). This function clears the message of any enum that is
`Failed`:

```rust
use cgp::core::field::traits::{ExtractField, HasExtractorMut};
use cgp::prelude::*;

pub fn clear_message<'a, Event>(event: &'a mut Event)
where
    Event: HasExtractorMut,
    Event::ExtractorMut<'a>: ExtractField<Symbol!("Failed"), Value = &'a mut String>,
{
    if let Ok(message) = event.extractor_mut().extract_field(PhantomData) {
        message.clear();
    }
}
```

## Forms

```rust
pub trait HasExtractorMut {
    type ExtractorMut<'a>
    where
        Self: 'a;

    fn extractor_mut(&mut self) -> Self::ExtractorMut<'_>;
}
```

Import the trait from `cgp::core::field::traits`.
[`#[derive(ExtractField)]`](../shapes/derive_extract_field.md) implements it.

The enum stays borrowed as long as the extractor or a payload is in use. The bound on the lifetime
has the limit that [`HasExtractorRef`](./has_extractor_ref.md#errors) describes.

Source:
[`extract_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/extract_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
