---
title: 'ValueGetter — an owned value'
description: 'The trait of the CGP getters that return an owned value for an #[implicit] argument, and how to write one that computes its value.'
sidebar_label: 'ValueGetter'
sidebar_position: 16
slug: /reference/traits/field-access/value_getter
---

# `ValueGetter`

`ValueGetter<Context, Tag>` is the trait of the getters that return an owned value for an
[`#[implicit]`](./implicit.md) argument, in [Context-Generic Programming (CGP)](/docs/).
[`CopyField`](./copy_field.md) and [`CloneField`](./clone_field.md) implement it for a
[field](./index.md). One of your own can compute the value:

```rust
use core::time::Duration;

use cgp::core::field::traits::{HasField, ValueGetter};
use cgp::prelude::*;

pub struct FromSeconds;

impl<Context, Tag> ValueGetter<Context, Tag> for FromSeconds
where
    Context: HasField<Tag, Value = u64>,
{
    type Value = Duration;

    fn get_value(context: &Context, _tag: PhantomData<Tag>) -> Duration {
        Duration::from_secs(*context.get_field(PhantomData::<Tag>))
    }
}

#[cgp_fn]
pub fn total_wait(
    &self,
    #[implicit(FromSeconds)] timeout: Duration,
    #[implicit] retries: u32,
) -> Duration {
    timeout * retries
}
```

The field `timeout` holds a number of seconds, and the function gets a `Duration`.

## Forms

```rust
pub trait ValueGetter<Context, Tag> {
    type Value;

    fn get_value(context: &Context, _tag: PhantomData<Tag>) -> Self::Value;
}
```

- **`Self`** is the getter, and `Context` the type with the field.
- **`Tag`** is the name of the argument, here `Symbol!("timeout")`.
- **`Value`** is the type of the argument. It cannot borrow from the context. For a borrow,
  implement [`FieldGetter`](./field_getter.md).

The trait comes from `cgp::core::field::traits`. It is no component, and the argument names its
getter itself, so no table can change the choice.

Source:
[`value_getter.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/value_getter.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
