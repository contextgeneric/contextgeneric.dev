---
title: 'Error handling'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The CGP constructs for errors: the abstract error type of a context, raising and wrapping an error, and the providers that do it.'
---

# Error handling

These constructs of [Context-Generic Programming (CGP)](/docs/) raise errors and add details to them,
in code that leaves the error type to the context.

## The constructs

- [`HasErrorType`](./has_error_type.md)
- [`CanRaiseError`](./can_raise_error.md)
- [`CanWrapError`](./can_wrap_error.md)
- [`RaiseFrom`](./raise_from.md)
- [`ReturnError`](./return_error.md)
- [`RaiseInfallible`](./raise_infallible.md)
- [`DebugError`](./debug_error.md)
- [`DisplayError`](./display_error.md)
- [`DiscardDetail`](./discard_detail.md)
- [`PanicOnError`](./panic_on_error.md)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
