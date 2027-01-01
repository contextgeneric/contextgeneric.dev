---
title: 'UpdateField — change the state of a field'
description: 'The trait under every step of a generic Rust struct builder: it moves a field from one state to another, and returns what the field held.'
sidebar_label: 'UpdateField'
sidebar_position: 5
slug: /reference/traits/builder/update_field
---

# `UpdateField`

`UpdateField` moves a field of an [unfinished struct](./index.md) from any state to another, in
[Context-Generic Programming (CGP)](/docs/).
[`#[derive(BuildField)]`](../shapes/derive_build_field.md) writes it, and
[`build_field`](./build_field.md) and [`take_field`](./take_field.md) call it. You call it yourself
for the other changes, such as to unset an [optional field](../optional-fields/index.md):

```rust
use cgp::core::field::impls::IsOptional;
use cgp::core::field::traits::UpdateField;
use cgp::prelude::*;

pub fn unset_host<Partial>(partial: Partial) -> Partial::Output
where
    Partial: UpdateField<Symbol!("host"), IsOptional, Mapper = IsOptional>,
{
    let (_old, partial) = partial.update_field(PhantomData, None);

    partial
}
```

## Forms

```rust
pub trait UpdateField<Tag, M: MapType> {
    type Value;
    type Mapper: MapType;
    type Output;

    fn update_field(
        self,
        _tag: PhantomData<Tag>,
        value: M::Map<Self::Value>,
    ) -> (<Self::Mapper as MapType>::Map<Self::Value>, Self::Output);
}
```

Import the trait from `cgp::core::field::traits`, and the states from `cgp::core::field::impls`. `M`
is the state after the call, and `Mapper` the state before it. The state decides what the call takes
and returns:

| State | Stands for | Holds |
| --- | --- | --- |
| `IsNothing` | The field is not set | `()` |
| `IsPresent` | The field is set | The value |
| `IsOptional` | The program knows, and the type does not | An `Option` of the value |

Two traits are this one with both states fixed:

| Trait | The same as |
| --- | --- |
| `BuildField<Tag>` | `UpdateField<Tag, IsPresent, Mapper = IsNothing>` |
| `TakeField<Tag>` | `UpdateField<Tag, IsNothing, Mapper = IsPresent>` |

To change all fields at once, use [`TransformMapFields`](../maps/transform_map_fields.md).

## Errors

**rustc cannot tell the new state from the value.** A call as a method fails with `E0284`, `type
annotations needed`, unless a bound fixes `M`, as in `unset_host`. Name the trait with the state:

```rust
let (_old, partial) = UpdateField::<Symbol!("first_name"), IsPresent>::update_field(
    Person::builder(),
    PhantomData,
    "Ada".to_owned(),
);
```

Source:
[`update_field.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-field/src/traits/update_field.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
