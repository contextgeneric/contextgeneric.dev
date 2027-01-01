---
title: 'Change all fields of a struct at once'
description: 'Apply one function to every field of a Rust struct, in code that does not know the struct, and the markers that say how each field is stored.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Maps over fields

These traits of [Context-Generic Programming (CGP)](/docs/) change every field of a struct in the
same way, without a line for each.

## Example

`Trim` says what happens to one field, and `clean` applies it to all fields of a `Contact`:

```rust
use cgp::core::field::impls::IsPresent;
use cgp::core::field::traits::{FinalizeBuild, IntoBuilder, TransformMap, TransformMapFields};
use cgp::prelude::*;

pub struct Trim;

impl TransformMap<IsPresent, IsPresent, String> for Trim {
    fn transform_mapped(value: String) -> String {
        value.trim().to_owned()
    }
}

#[derive(CgpData)]
pub struct Contact {
    pub name: String,
    pub city: String,
}

pub fn clean(contact: Contact) -> Contact {
    TransformMapFields::<Trim, IsPresent>::transform_map_fields(contact.into_builder())
        .finalize_build()
}
```

A field of another type needs its own impl. Without one, `clean` does not compile, so no field is
forgotten.

## How a field is stored

The two `IsPresent` of `Trim` stand for the state of a field before and after the change. A
[builder](../builder-traits/index.md) and an [extractor](../extraction/index.md) have such a marker
for each field or variant. It decides what is stored there. For a field of the type `T`:

| Marker | Stores | Means |
| --- | --- | --- |
| `IsPresent` | `T` | The field is set, or the variant is still possible |
| `IsNothing` | `()` | The field is not set |
| `IsOptional` | `Option<T>` | The field [may be set](../optional-fields/index.md) |
| `IsVoid` | [`Void`](../../type-level/void.md), a type without values | The variant is ruled out |

You meet the markers in errors. A `__PartialContact<IsPresent, IsNothing>` is a `Contact` whose
`name` is set and whose `city` is not.

[Extensible records](/docs/concepts/extensible-records) explains what the states make possible.

## When to use it

Code that knows the struct writes the change for each field. The changes that most programs need
exist already:

| You want to | Use |
| --- | --- |
| Fill the missing fields with defaults | [`finalize_with_default`](../optional-fields/can_finalize_with_default.md) |
| Make all fields optional | [`to_optional`](../optional-fields/to_optional.md) |
| Change or fill all fields by a rule of your own | [`TransformMap`](./transform_map.md) and [`TransformMapFields`](./transform_map_fields.md) |
| Change one field | [`TakeField`](../builder-traits/take_field.md) and [`BuildField`](../builder-traits/build_field.md) |
| Read all fields | A walk over the [shape](../shapes/index.md) |
| Change every type in a list, without values | [`MapFields`](./map_fields.md) |

## Rules for the group

- **Imports:** the traits come from `cgp::core::field::traits`, and the markers from
  `cgp::core::field::impls`.
- **Only the fields of a struct can be changed.** `TransformMapFields` takes a builder, and not the
  struct itself or the extractor of an enum.
- **The struct** derives [`CgpData`](../shapes/derive_cgp_data.md), or both `HasFields` and
  `BuildField`.

## The constructs

These two change values:

| Construct | What it does |
| --- | --- |
| [`TransformMap`](./transform_map.md) | Says how one field changes |
| [`TransformMapFields`](./transform_map_fields.md) | Applies the change to all fields |

The others are about types alone:

| Construct | What it does |
| --- | --- |
| [`MapType`](./map_type.md) | Is the trait of the markers |
| [`MapTypeRef`](./map_type_ref.md) | Says how a borrowed extractor holds its payloads |
| [`MapFields`](./map_fields.md) | Changes every entry of a type-level list |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
