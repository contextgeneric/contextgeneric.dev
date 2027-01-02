---
title: 'HasRuntimeType — name a runtime type'
description: 'The CGP abstract type for the runtime of an application, with the two ways to bind it and the alias RuntimeOf for plain generic code.'
sidebar_label: 'HasRuntimeType'
sidebar_position: 15
slug: /reference/components/has_runtime_type
---

# `HasRuntimeType`

`HasRuntimeType` names the type of the [runtime](./has_runtime.md) that a context of
[Context-Generic Programming (CGP)](/docs/) uses. It is an [abstract
type](../../abstract-types/index.md), which each context binds in its table:

```rust
use cgp::extra::runtime::runtime_type_provider;
use cgp::prelude::*;

pub struct SystemRuntime;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;
        type @cgp.extra.runtime.runtime_type_provider::Runtime = SystemRuntime;
    }
}
```

## Forms

```rust
#[cgp_type]
#[prefix(@cgp.extra.runtime in DefaultNamespace)]
pub trait HasRuntimeType {
    type Runtime;
}

pub type RuntimeOf<Context> = <Context as HasRuntimeType>::Runtime;
```

All names come from `cgp::extra::runtime`. The type has no bound, so code that uses a runtime asks
for what it needs, as [`is_expired`](./has_runtime.md) does.

- **Without `DefaultNamespace`,** the statement is
  `type runtime_type_provider::Runtime = SystemRuntime;`.
- **In a function or a provider,** `#[use_type(HasRuntimeType.Runtime)]` imports the name `Runtime`.
- **In plain generic code,** write `RuntimeOf<App>`.

Source:
[`has_runtime_type.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-runtime/src/traits/has_runtime_type.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
