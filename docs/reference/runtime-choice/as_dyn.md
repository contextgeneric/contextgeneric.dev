---
title: 'AsDyn — a provider as a value'
description: 'The wrapper that turns a CGP provider, which is only a type, into a value that a context can hold in a field as a trait object.'
sidebar_label: 'AsDyn'
sidebar_position: 3
slug: /reference/providers/as_dyn
---

# `AsDyn`

`AsDyn` turns a [provider](/docs/reference/glossary#provider) of
[Context-Generic Programming (CGP)](/docs/) into a value that a field can hold, for a [runtime
choice](./index.md).

```rust
use std::sync::Arc;

use cgp::core::component::AsDyn;

let notifier: Arc<dyn DynNotifier<App> + Send + Sync> =
    Arc::new(AsDyn::<NotifyByEmail>::new());
```

The value implements `DynNotifier`, the trait that [`#[derive_dyn]`](./derive_dyn.md) generates, and
passes each call on to `NotifyByEmail`. A context calls it through [`UseDyn`](./use_dyn.md).

## Forms

```rust
pub struct AsDyn<Provider>(pub PhantomData<fn() -> Provider>);
```

- **`AsDyn::<Provider>::new()`** creates the value. It is a `const fn`, and `Default` gives the same
  value.
- **The provider** can be any provider of the component, including a [higher-order
  provider](/docs/concepts/higher-order-providers) such as `NotifyTwice<NotifyByEmail>`.
- **The value holds nothing,** and is `Send` and `Sync` for every provider. For a value with state,
  implement the generated trait for [a type of your own](./derive_dyn.md#a-type-of-your-own).

## Errors

**A provider that the context cannot satisfy.** The compiler checks the provider where its value
becomes a trait object of `App`. Suppose that `GreetByTitle` reads a field `title`, which `App`
lacks:

```rust
let app = App {
    name: "Ada".to_owned(),
    greeter: Box::new(AsDyn::<GreetByTitle>::new()),
};
```

The error leads with the provider, and the missing field is only in a note further down:

```text
error[E0277]: the trait bound `GreetByTitle: Greeter<App>` is not satisfied
```

Name the provider in a check, as the [rules of the group](./index.md#rules-for-the-group) show.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) then leads with the cause:

```text
error[E0277]: [CGP-E002] missing field `title` on `App`
```

Source:
[`as_dyn.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/as_dyn.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
