---
title: 'StaticFormat — write a name into a formatter'
description: 'The trait with which CGP prints the name of a field from its type alone. Use it to implement Display for a Rust struct that holds only PhantomData.'
sidebar_label: 'StaticFormat'
sidebar_position: 14
slug: /reference/traits/formatting/static_format
---

# `StaticFormat`

`StaticFormat` writes a [name as a type](./index.md) into a formatter, without a value of the name.
`Display` for a [`Symbol!`](./symbol.md) of [Context-Generic Programming (CGP)](/docs/) calls it.
You need it yourself for a struct that holds only the type:

```rust
use core::fmt::{self, Display, Formatter};

use cgp::core::base::traits::StaticFormat;
use cgp::prelude::*;

pub struct FieldName<Tag>(pub PhantomData<Tag>);

impl<Tag> Display for FieldName<Tag>
where
    Tag: StaticFormat,
{
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        Tag::fmt(formatter)
    }
}
```

`FieldName(PhantomData::<Symbol!("width")>)` prints `width`.

## Forms

```rust
pub trait StaticFormat {
    fn fmt(f: &mut Formatter<'_>) -> Result<(), fmt::Error>;
}
```

The trait comes from `cgp::core::base::traits`. `Symbol!`, [`Chars`](./chars.md), and
[`Nil`](./nil.md) implement it, and [`Index`](./index_type.md) does not. For the text as a string,
use [`StaticString`](./static_string.md).

Source:
[`static_format.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-base-types/src/traits/static_format.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
