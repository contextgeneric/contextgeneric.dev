---
title: 'UseDyn — call the provider in a field'
description: 'The CGP provider that calls the value stored in a context''s field, so a component wired to it runs whichever implementation the field holds.'
sidebar_label: 'UseDyn'
sidebar_position: 2
slug: /reference/providers/use_dyn
---

# `UseDyn`

`UseDyn<Tag>` wires a component of [Context-Generic Programming (CGP)](/docs/) to the field `Tag` of
the [context](/docs/reference/glossary#context), and calls the [provider that the field
holds](./index.md).

```rust
use std::sync::Arc;

use cgp::core::component::{AsDyn, UseDyn};

#[derive(HasField)]
pub struct App {
    pub name: String,
    pub greeter: Arc<dyn DynGreeter<App>>,
}

delegate_components! {
    App {
        GreeterComponent: UseDyn<Symbol!("greeter")>,
    }
}

// `GreetCasually` and `GreetFormally` are two providers of the component.
let mut app = App {
    name: "Ada".to_owned(),
    greeter: Arc::new(AsDyn::<GreetCasually>::new()),
};
assert_eq!(app.greet(), "Hi, Ada!");

app.greeter = Arc::new(AsDyn::<GreetFormally>::new());
assert_eq!(app.greet(), "Good morning, Ada.");
```

## Forms

`UseDyn` serves every component with [`#[derive_dyn]`](./derive_dyn.md), and no other. It is a name
for the table, and a program never creates one:

```rust
pub struct UseDyn<Tag>(pub PhantomData<Tag>);
```

- **The tag** is [`Symbol!("greeter")`](../type-level/symbol.md) for a named field, or
  [`Index<0>`](../type-level/index_type.md) for a field of a tuple struct. The context needs
  [`#[derive(HasField)]`](../fields/derive_has_field.md).
- **The field** holds any pointer to the trait object, such as a `Box`, an `Arc`, an `Rc`, or a
  `&'static` reference. Add `+ Send + Sync` to the object where threads share the context.
- **The object** is of the generated trait, here `DynGreeter<App>`. The provider trait
  `Greeter<App>` has no methods with a `self`, so `dyn Greeter<App>` fails with `E0038`.

Each call borrows the field and makes one indirect call, through the
[vtable](/docs/reference/glossary#vtable) of the stored value.

Source:
[`use_dyn.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/use_dyn.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
