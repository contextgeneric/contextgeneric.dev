---
title: 'Optional fields'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The CGP traits that build a struct whose fields can be missing, and fill a missing field with its default or report it.'
---

# Optional fields

These traits of [Context-Generic Programming (CGP)](/docs/) build a struct whose fields can be missing
until the end, when a default fills them or an error names them.

## The constructs

- [`HasOptionalBuilder`](./has_optional_builder.md)
- [`ToOptional`](./to_optional.md)
- [`SetOptional`](./set_optional.md)
- [`FinalizeOptional`](./finalize_optional.md)
- [`CanFinalizeWithDefault`](./can_finalize_with_default.md)
- [`CanBuildWithDefault`](./can_build_with_default.md)
- [`TransformMapDefault`](./transform_map_default.md)
- [`TransformOptional`](./transform_optional.md)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
