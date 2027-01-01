---
title: 'Wiring'
sidebar_label: 'Overview'
sidebar_position: 0
description: 'The CGP constructs that choose a provider for each component of a context: the table macro, the trait behind the table, and the providers that forward a lookup.'
---

# Wiring

These constructs of [Context-Generic Programming (CGP)](/docs/) record, in a table on a context,
which provider implements each of its components.

## The constructs

- [`delegate_components!`](./delegate_components.md)
- [`DelegateComponent`](./delegate_component.md)
- [`UseContext`](./use_context.md)
- [`UseDefault`](./use_default.md)
- [`WithProvider`](./with_provider.md)
- [`WithContext`](./with_context.md)
- [`WithType`](./with_type.md)
- [`WithField`](./with_field.md)
- [`WithFieldRef`](./with_field_ref.md)
- [`WithDelegatedType`](./with_delegated_type.md)
- [`UseDelegate`](./use_delegate.md)
- [`#[derive_delegate]`](./derive_delegate.md)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
