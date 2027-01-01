---
title: 'DefaultNamespace — the built-in namespace'
description: 'The namespace that comes with CGP. It has the paths of the built-in components, takes yours through #[prefix], and applications join it in one line.'
sidebar_label: 'DefaultNamespace'
sidebar_position: 4
slug: /reference/traits/namespace/default_namespace
---

# `DefaultNamespace`

`DefaultNamespace` is the [namespace](./index.md) that comes with [Context-Generic Programming
(CGP)](/docs/). It has the routes of CGP's own components, and your crates can add theirs.

```rust
use cgp::core::error::error_type_provider::Error;
use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "Hello!".to_owned()
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;
        type @cgp.core.error.Error = String;

        @app.GreeterComponent: GreetHello,
    }
}
```

The path of `GreeterComponent` comes from the attribute, and that of the [error
type](../error-handling/has_error_type.md) from CGP.
[`#[prefix]`](./prefix.md#paths-of-cgps-own-components) lists CGP's paths.

## Forms

It is a trait in the prelude:

```rust
pub trait DefaultNamespace<Components> {
    type Delegate;
}
```

The type that implements it is the key, such as `GreeterComponent`. `Components` stands for the
table of the application that looks the key up, and `Delegate` is the answer. You name the trait in
these places, and macros write its impls:

| Code | What it does |
| --- | --- |
| [`#[prefix(@app in DefaultNamespace)]`](./prefix.md) | Adds the route of a component |
| [`namespace DefaultNamespace;`](./cgp_namespace.md#joining) | Joins the namespace |
| [`new AppNamespace: DefaultNamespace`](./cgp_namespace.md#the-header) | Inherits every entry |
| [`#[default_impl(GreeterComponent in DefaultNamespace)]`](./default_impl.md#a-component-without-a-prefix) | Binds a provider for a component without a prefix |

CGP binds no providers in it. A component of CGP works only after your table has an entry for its
path.

Source:
[`namespaces.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/namespaces.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
