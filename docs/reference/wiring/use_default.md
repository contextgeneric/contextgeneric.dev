---
title: 'UseDefault — the default methods of a trait'
description: 'The CGP provider name for a component whose methods all have default bodies: an empty #[cgp_impl], the entry in the table, and what the impl has to repeat.'
sidebar_label: 'UseDefault'
sidebar_position: 4
slug: /reference/providers/use_default
---

# `UseDefault`

`UseDefault` is a [provider](/docs/reference/glossary#provider) without code of its own in
[Context-Generic Programming (CGP)](/docs/). It stands for the default methods of a trait in a
[table](./index.md), once you have written an empty impl for it:

```rust
use cgp::core::component::UseDefault;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String {
        "Hello!".to_owned()
    }
}

#[cgp_impl(UseDefault)]
impl Greeter {}

pub struct App;

delegate_components! {
    App {
        GreeterComponent: UseDefault,
    }
}
```

`App.greet()` returns `"Hello!"`.

## Forms

```rust
pub struct UseDefault;
```

CGP generates no impl for `UseDefault`, so it serves only the components for which you write one.
The impl has to be in the crate of the component. In another crate, it fails with `E0210`, because
neither the trait nor `UseDefault` belongs to it. Use a provider of your own there, as
`#[cgp_impl(new GreetDefault)]`.

A single type does not need an entry for the defaults. `impl CanGreet for App {}` gives it the same
methods.

A default method can call another trait, which is `HasName` here. The impl then has to ask for this
trait with [`#[uses]`](../dependencies/uses.md), although the component names it already:

```rust
#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[cgp_component(Greeter)]
#[extend(HasName)]
pub trait CanGreet {
    fn greet(&self) -> String {
        format!("Hello, {}!", self.name())
    }
}

#[cgp_impl(UseDefault)]
#[uses(HasName)]
impl Greeter {}
```

Without this line, the impl fails with `E0277`, and [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) names what is missing:

```text
error[E0277]: [CGP-E036] the provider trait `Greeter` requires `HasName` of the context, but the provider `UseDefault` does not declare it
  = help: declare it as a dependency with `#[uses(HasName)]`
```

Source:
[`use_default.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/use_default.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
