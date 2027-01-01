---
title: 'IsTypeComponent — the keys of types'
description: 'The marker trait of the keys that a type statement in a CGP wiring table accepts, and how to mark a key of your own.'
sidebar_label: 'IsTypeComponent'
sidebar_position: 7
slug: /reference/traits/is_type_component
---

# `IsTypeComponent`

`IsTypeComponent` marks the key of an [abstract type](./index.md) in [Context-Generic Programming
(CGP)](/docs/). The [`type` statement](../wiring/delegate_components.md#the-type-statement) of a
table accepts only a key with this marker.
[`#[cgp_type]`](./cgp_type.md) writes it, so you meet the trait in expansions and seldom name it.

Through the marker, the compiler finds a wrong import. Here `Error` is the one of the standard
library, and not the key of the error type:

```rust
use std::fmt::Error;

use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        type Error = String;
    }
}
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the right key:

```text
error[E0277]: [CGP-E063] `std::fmt::Error` is not the key of an abstract type, but a `type` statement binds one
  = help: name the key of `HasErrorType` instead: `cgp::core::error::error_type_provider::Error`
```

An entry with a colon, as `Error: UseType<String>`, compiles with the wrong key.

## Forms

```rust
pub trait IsTypeComponent {}

pub struct TypeKey<K: IsTypeComponent>(pub PhantomData<K>);
```

Both come from `cgp::core::component`. The code of a `type` statement asks for the marker with the
bound `TypeKey<K>: Sized`.

### A key of your own

Implement the trait when your own [component](../components/cgp_component.md) has an impl of its
provider trait for [`UseType`](./use_type_provider.md). This trait has a constant beside its type,
so `#[cgp_type]` does not take it:

```rust
use cgp::core::component::IsTypeComponent;
use cgp::prelude::*;

#[cgp_component(TextTypeProvider)]
pub trait HasTextType {
    type Text;

    const NAME: &str = "text";
}

#[cgp_provider]
impl<Context, Type> TextTypeProvider<Context> for UseType<Type> {
    type Text = Type;
}

impl IsTypeComponent for TextTypeProviderComponent {}

pub struct Document;

delegate_components! {
    Document {
        type TextTypeProviderComponent = String;
    }
}
```

The marker is a promise that `UseType<T>` provides the key. The compiler does not check it.

Source:
[`is_type_component.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/traits/is_type_component.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
