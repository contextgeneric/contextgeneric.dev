---
title: 'Extensible data'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The CGP constructs that let generic code build and read a struct or an enum by the names of its fields and variants.'
---

# Extensible data

These constructs of [Context-Generic Programming (CGP)](/docs/) let generic code build and read a
struct or an enum by the names of its fields and variants. Most programs need only the derives and
the builder functions.

## The constructs

| Part | Constructs |
| --- | --- |
| [Derives and shapes](./shapes/index.md) | [`#[derive(CgpData)]`](./shapes/derive_cgp_data.md), [`#[derive(CgpRecord)]`](./shapes/derive_cgp_record.md), [`#[derive(CgpVariant)]`](./shapes/derive_cgp_variant.md), [`#[derive(HasFields)]`](./shapes/derive_has_fields.md), [`#[derive(BuildField)]`](./shapes/derive_build_field.md), [`#[derive(ExtractField)]`](./shapes/derive_extract_field.md), [`#[derive(FromVariant)]`](./shapes/derive_from_variant.md), [`Struct!`](./shapes/struct.md), [`Enum!`](./shapes/enum.md), [`HasFields`](./shapes/has_fields.md), [`HasFieldsRef`](./shapes/has_fields_ref.md), [`ToFields`](./shapes/to_fields.md), [`FromFields`](./shapes/from_fields.md), [`ToFieldsRef`](./shapes/to_fields_ref.md) |
| [Builder functions](./builder-functions/index.md) | [`#[builder]`](./builder-functions/builder.md), [`#[cgp_builder]`](./builder-functions/cgp_builder.md), [`#[use_builder]`](./builder-functions/use_builder.md), [`#[finalize]`](./builder-functions/finalize.md) |
| [Builder traits](./builder-traits/index.md) | [`HasBuilder`](./builder-traits/has_builder.md), [`IntoBuilder`](./builder-traits/into_builder.md), [`BuildField`](./builder-traits/build_field.md), [`TakeField`](./builder-traits/take_field.md), [`UpdateField`](./builder-traits/update_field.md), [`FinalizeBuild`](./builder-traits/finalize_build.md), [`PartialData`](./builder-traits/partial_data.md) |
| [Optional fields](./optional-fields/index.md) | [`HasOptionalBuilder`](./optional-fields/has_optional_builder.md), [`ToOptional`](./optional-fields/to_optional.md), [`SetOptional`](./optional-fields/set_optional.md), [`FinalizeOptional`](./optional-fields/finalize_optional.md), [`CanFinalizeWithDefault`](./optional-fields/can_finalize_with_default.md), [`CanBuildWithDefault`](./optional-fields/can_build_with_default.md), [`TransformMapDefault`](./optional-fields/transform_map_default.md), [`TransformOptional`](./optional-fields/transform_optional.md) |
| [Extraction](./extraction/index.md) | [`ExtractField`](./extraction/extract_field.md), [`HasExtractor`](./extraction/has_extractor.md), [`HasExtractorRef`](./extraction/has_extractor_ref.md), [`HasExtractorMut`](./extraction/has_extractor_mut.md), [`FinalizeExtract`](./extraction/finalize_extract.md), [`FinalizeExtractResult`](./extraction/finalize_extract_result.md), [`FromVariant`](./extraction/from_variant.md) |
| [Casts](./casts/index.md) | [`CanUpcast`](./casts/can_upcast.md), [`CanDowncast`](./casts/can_downcast.md), [`CanDowncastFields`](./casts/can_downcast_fields.md), [`CanBuildFrom`](./casts/can_build_from.md) |
| [Maps over fields](./maps/index.md) | [`MapType`](./maps/map_type.md), [`MapTypeRef`](./maps/map_type_ref.md), [`MapFields`](./maps/map_fields.md), [`TransformMap`](./maps/transform_map.md), [`TransformMapFields`](./maps/transform_map_fields.md), [`AppendProduct`](./maps/append_product.md), [`ConcatProduct`](./maps/concat_product.md) |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
