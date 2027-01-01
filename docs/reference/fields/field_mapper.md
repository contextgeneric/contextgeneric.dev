---
title: 'FieldMapper — read through a field'
description: 'The method map_field of every CGP field getter, which reads a field of a field in generic code without a bound on a lifetime.'
sidebar_label: 'FieldMapper'
sidebar_position: 17
slug: /reference/traits/field-access/field_mapper
---

# `FieldMapper`

`FieldMapper` gives every [`FieldGetter`](./field_getter.md) of [Context-Generic Programming
(CGP)](/docs/) a method `map_field`. It reads through a [field](./index.md) into a part of it,
inside a provider that does not know the type between.

```rust
use cgp::core::field::impls::UseField;
use cgp::core::field::traits::{FieldMapper, HasField};
use cgp::prelude::*;

#[cgp_component(PortReader)]
pub trait CanReadPort {
    fn port(&self) -> &u16;
}

#[cgp_impl(new ReadConfigPort)]
impl<Config> PortReader
where
    Self: HasField<Symbol!("config"), Value = Config>,
    Config: HasField<Symbol!("port"), Value = u16>,
{
    fn port(&self) -> &u16 {
        <UseField<Symbol!("config")>>::map_field(self, PhantomData::<()>, |config| {
            config.get_field(PhantomData)
        })
    }
}
```

Two calls of `get_field` one after the other fail here with `E0311`, because Rust does not know how
long `Config` lives. [`ChainGetters`](./chain_getters.md) and [two `#[implicit]`
arguments](./implicit.md#a-field-of-another-argument) are shorter forms for the same read.
`ChainGetters` uses `map_field` itself.

## Forms

```rust
pub trait FieldMapper<Context, Tag>: FieldGetter<Context, Tag> {
    fn map_field<T>(
        context: &Context,
        _tag: PhantomData<Tag>,
        mapper: impl for<'a> FnOnce(&'a Self::Value) -> &'a T,
    ) -> &T;
}
```

The trait comes from `cgp::core::field::traits`. CGP implements it for each getter, so you do not
have to. The getter and the tag have to be `'static`, as all getters and names of CGP are. The
closure returns a borrow from the value that it gets, and cannot return an owned value.

Source:
[`field_mapper.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/field_mapper.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
