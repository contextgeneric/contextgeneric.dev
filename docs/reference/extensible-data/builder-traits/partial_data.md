---
title: 'PartialData — what a builder is for'
description: 'Name the Rust struct or enum that an unfinished value belongs to, in generic code that holds the value before it is complete.'
sidebar_label: 'PartialData'
sidebar_position: 7
slug: /reference/traits/builder/partial_data
---

# `PartialData`

`PartialData` names the struct that an [unfinished value](./index.md) is for, in [Context-Generic
Programming (CGP)](/docs/). The derives implement it, and you meet it as `Target` in the bounds of
other traits:

```rust
use cgp::core::field::traits::PartialData;

pub fn target_name<Partial>(_partial: &Partial) -> &'static str
where
    Partial: PartialData,
{
    core::any::type_name::<Partial::Target>()
}
```

For `Person::builder()`, the function returns the name of `Person`, and the same once some fields
are set.

## Forms

```rust
pub trait PartialData {
    type Target;
}
```

Import the trait from `cgp::core::field::traits`.

- **Every state has it,** also the one without any field. To ask for a complete value, use
  [`FinalizeBuild`](./finalize_build.md), which includes this trait.
- **Enums have it too.** While an enum is [matched variant by variant](../extraction/index.md), the
  rest has the enum as its `Target`.

Source:
[`partial_data.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/partial_data.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
