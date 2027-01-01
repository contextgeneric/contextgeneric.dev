---
title: 'CanUseComponent — the bound of a check'
description: 'The CGP trait that check_components! asks for: it holds when a type has an entry for a component and its provider has what it needs.'
sidebar_label: 'CanUseComponent'
sidebar_position: 3
slug: /reference/traits/wiring/can_use_component
---

# `CanUseComponent`

`CanUseComponent<Component>` holds for a type whose wiring of a component is complete, in
[Context-Generic Programming (CGP)](/docs/). The macros for a [check](./index.md) ask for it, and
you meet its name in their errors. You can also write the bound yourself:

```rust
use cgp::core::component::CanUseComponent;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

delegate_components! {
    Person {
        GreeterComponent: GreetHello,
    }
}

pub fn assert_wiring()
where
    Person: CanUseComponent<GreeterComponent>,
{
}
```

## Forms

```rust
pub trait CanUseComponent<Component, Params: ?Sized = ()> {}
```

`Self` is the type with the table, and `Component` the key. `Params` has the type parameters of the
trait, in the form that [`IsProviderFor`](./is_provider_for.md#forms) gives.

One impl covers every type:

```rust
impl<Context, Component, Params: ?Sized> CanUseComponent<Component, Params> for Context
where
    Context: DelegateComponent<Component>,
    Context::Delegate: IsProviderFor<Component, Context, Params>,
{
}
```

Each of its bounds can fail, and rustc's output shows which one did:

- **[`DelegateComponent`](../wiring/delegate_component.md):** the table has no entry for the
  component.
- **[`IsProviderFor`](./is_provider_for.md):** the provider in the entry lacks something, which the
  error names.

A type that implements the trait of the component itself fails the first one, although the trait
works. Leave such a component out of a check.

Source:
[`can_use_component.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/traits/can_use_component.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
