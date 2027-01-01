---
title: 'DefaultImpls1 — a default for each type'
description: 'The table in which CGP providers register as the default for one type of a component, and from which a for loop copies them into an application.'
sidebar_label: 'DefaultImpls1'
sidebar_position: 5
slug: /reference/traits/namespace/default_impls1
---

# `DefaultImpls1`

`DefaultImpls1` holds the default [providers](/docs/reference/glossary#provider) that a component of
[Context-Generic Programming (CGP)](/docs/) has for single types. Providers register in it with
[`#[default_impl]`](./default_impl.md). A loop then copies them into the table of an application or
a [namespace](./index.md).

```rust
use cgp::core::component::DefaultImpls1;
use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: &Value) -> String;
}

#[cgp_impl(new ShowString)]
#[default_impl(String in DefaultImpls1<ShowerComponent>)]
impl Shower<String> {
    fn show(&self, value: &String) -> String {
        value.clone()
    }
}

pub struct App;

delegate_components! {
    App {
        open ShowerComponent;

        for <Value, Provider> in DefaultImpls1<ShowerComponent> {
            @ShowerComponent.Value: Provider,
        }
    }
}
```

Without the loop, a default has no effect.
[`cgp_namespace!`](./cgp_namespace.md#copying-entries-with-a-loop) has the rules for it.

## Forms

```rust
pub trait DefaultImpls1<Component, Components> {
    type Delegate;
}
```

The trait comes from `cgp::core::component`. The type that implements it is the one that the default
is for, here `String`. `Component` is the key of the component, and `Components` stands for the
table of the application. `#[default_impl]` writes this impl:

```rust
impl<__Components__> DefaultImpls1<ShowerComponent, __Components__> for String {
    type Delegate = ShowString;
}
```

Each type has one default for a component. For a second set of defaults, declare a namespace of your
own, as `cgp_namespace! { new DefaultShowers }`, and register with `String in DefaultShowers`.

Source:
[`namespaces.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/namespaces.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
