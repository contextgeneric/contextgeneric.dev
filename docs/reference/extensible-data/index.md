---
title: 'Extensible data'
description: 'Build and read a Rust struct or enum by the names of its fields and variants, from code that does not know the type: derives, builders, and casts.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Extensible data

Rust code names a type to build it, and to read its fields. With the constructs on this page,
[Context-Generic Programming (CGP)](/docs/) lets code do both for a struct or an enum that it does
not know. Most programs need only the derives and the builder functions.

## Example

`hire` moves the fields of a `Person` into an `Employee`, and adds the one that is missing:

```rust
use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
use cgp::prelude::*;

#[derive(CgpData)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

#[derive(CgpData)]
pub struct Employee {
    pub employee_id: u64,
    pub first_name: String,
    pub last_name: String,
}

pub fn hire(person: Person, employee_id: u64) -> Employee {
    Employee::builder()
        .build_from(person)
        .build_field(PhantomData::<Symbol!("employee_id")>, employee_id)
        .finalize_build()
}
```

`hire` names no field that both types have. When both get a field `email`, it stays as it is. When
`Employee` alone gets one, `hire` no longer compiles, because nothing sets it.

## Fields as a list

`#[derive(CgpData)]` describes a struct as a list of names and types, its
[shape](/docs/reference/glossary#shape). For `Person`, this is the type
`Struct! { first_name: String, last_name: String }`. `build_from` goes through that list while the
program is compiled, and moves each field to the one with the same name.

An enum has a list of its variants. A value of a small enum can therefore become one of a larger
enum with the same variants:

```rust
use cgp::core::field::impls::CanUpcast;
use cgp::prelude::*;

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

#[derive(CgpData)]
pub enum RoundShape {
    Circle(Circle),
}

#[derive(CgpData)]
pub enum Shape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub fn widen(shape: RoundShape) -> Shape {
    shape.upcast(PhantomData::<Shape>)
}
```

## Values that are not complete

`Employee::builder()` returns a value that has none of its fields yet. Each step returns a value of
another type, which says what is set. `finalize_build` exists only when everything is there, so a
forgotten field does not compile, and the program needs no check of its own.

An enum is taken apart in the same way. Each step tries one variant, and returns either its payload
or a value that can no longer be that variant. When no variant is left, the match is complete.

[Extensible records](/docs/concepts/extensible-records) and [extensible
variants](/docs/concepts/extensible-variants) explain the two ideas.

## When to use it

Code that knows its types does not need this group. A struct literal already refuses a missing
field, and a `match` a missing variant. For the other cases, start from what you want to do:

| You want to | Use |
| --- | --- |
| Build an application from one function for each field | [Builder functions](./builder-functions/index.md) |
| Give each variant of an enum a handler of its own | [`UseDispatch`](../enum-dispatch/index.md) |
| Go through all fields of any struct, as a serializer does | [`#[derive(HasFields)]`](./shapes/derive_has_fields.md) |
| Move the fields of one struct into another | [`CanBuildFrom`](./casts/can_build_from.md) |
| Turn a value of one enum into another | [`CanUpcast`](./casts/can_upcast.md) or [`CanDowncast`](./casts/can_downcast.md) |
| Fill the missing fields with defaults | [Optional fields](./optional-fields/index.md) |
| Handle one variant of any enum that has it | [Extraction](./extraction/index.md) |
| Change every field of a struct by one rule | [Maps over fields](./maps/index.md) |
| Read one field of a type by its name | An [`#[implicit]`](../fields/implicit.md) argument |

## Rules for the group

- **Imports:** the derives, `Struct!`, `Enum!`, `Symbol!`, and the attributes for builder functions
  are in the prelude. The traits come from `cgp::core::field::traits`, and the casts from
  `cgp::core::field::impls`.
- **Only your own types take part.** The derive goes on the definition, so a struct of another crate
  has no shape unless that crate derives it. Move its fields into a struct of your own.
- **The name and the type of a field both count.** `build_from` does not move a `u32` into a field
  of the type `u64`.
- **A variant holds one unnamed field or none** in everything but
  [`#[derive(HasFields)]`](./shapes/derive_has_fields.md).

## The constructs

Each part has a page with a line on every construct. The first two are for most programs, and the
others are the traits that they rest on:

| Part | Constructs |
| --- | --- |
| [Derives and shapes](./shapes/index.md) | [`#[derive(CgpData)]`](./shapes/derive_cgp_data.md), [`#[derive(CgpRecord)]`](./shapes/derive_cgp_record.md), [`#[derive(CgpVariant)]`](./shapes/derive_cgp_variant.md), [`#[derive(HasFields)]`](./shapes/derive_has_fields.md), [`#[derive(BuildField)]`](./shapes/derive_build_field.md), [`#[derive(ExtractField)]`](./shapes/derive_extract_field.md), [`#[derive(FromVariant)]`](./shapes/derive_from_variant.md), [`Struct!`](./shapes/struct.md), [`Enum!`](./shapes/enum.md), [`HasFields`](./shapes/has_fields.md), [`HasFieldsRef`](./shapes/has_fields_ref.md), [`ToFields`](./shapes/to_fields.md), [`FromFields`](./shapes/from_fields.md), [`ToFieldsRef`](./shapes/to_fields_ref.md) |
| [Builder functions](./builder-functions/index.md) | [`#[builder]`](./builder-functions/builder.md), [`#[cgp_builder]`](./builder-functions/cgp_builder.md), [`#[use_builder]`](./builder-functions/use_builder.md), [`#[finalize]`](./builder-functions/finalize.md) |
| [Builder traits](./builder-traits/index.md) | [`HasBuilder`](./builder-traits/has_builder.md), [`IntoBuilder`](./builder-traits/into_builder.md), [`BuildField`](./builder-traits/build_field.md), [`TakeField`](./builder-traits/take_field.md), [`UpdateField`](./builder-traits/update_field.md), [`FinalizeBuild`](./builder-traits/finalize_build.md), [`PartialData`](./builder-traits/partial_data.md) |
| [Optional fields](./optional-fields/index.md) | [`HasOptionalBuilder`](./optional-fields/has_optional_builder.md), [`ToOptional`](./optional-fields/to_optional.md), [`SetOptional`](./optional-fields/set_optional.md), [`FinalizeOptional`](./optional-fields/finalize_optional.md), [`CanFinalizeWithDefault`](./optional-fields/can_finalize_with_default.md), [`CanBuildWithDefault`](./optional-fields/can_build_with_default.md), [`TransformMapDefault`](./optional-fields/transform_map_default.md), [`TransformOptional`](./optional-fields/transform_optional.md) |
| [Extraction](./extraction/index.md) | [`HasExtractor`](./extraction/has_extractor.md), [`HasExtractorRef`](./extraction/has_extractor_ref.md), [`HasExtractorMut`](./extraction/has_extractor_mut.md), [`ExtractField`](./extraction/extract_field.md), [`FinalizeExtractResult`](./extraction/finalize_extract_result.md), [`FinalizeExtract`](./extraction/finalize_extract.md), [`FromVariant`](./extraction/from_variant.md) |
| [Casts](./casts/index.md) | [`CanUpcast`](./casts/can_upcast.md), [`CanDowncast`](./casts/can_downcast.md), [`CanDowncastFields`](./casts/can_downcast_fields.md), [`CanBuildFrom`](./casts/can_build_from.md) |
| [Maps over fields](./maps/index.md) | [`TransformMap`](./maps/transform_map.md), [`TransformMapFields`](./maps/transform_map_fields.md), [`MapType`](./maps/map_type.md), [`MapTypeRef`](./maps/map_type_ref.md), [`MapFields`](./maps/map_fields.md) |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
