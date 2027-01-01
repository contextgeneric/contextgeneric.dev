---
title: 'Computer — a step that always succeeds'
description: 'The CGP component for a synchronous computation that cannot fail: how to write a provider, wire it, and call compute on a context.'
sidebar_label: 'Computer'
sidebar_position: 1
slug: /reference/components/handler/computer
---

# `Computer`

`Computer` is the [handler component](./index.md) of [Context-Generic Programming (CGP)](/docs/) for
a step that neither fails nor waits.

```rust
use cgp::extra::handler::{CanCompute, Computer, ComputerComponent};
use cgp::prelude::*;

#[cgp_impl(new ToFahrenheit)]
impl<Code> Computer<Code, f64> {
    type Output = f64;

    fn compute(&self, _code: PhantomData<Code>, celsius: f64) -> f64 {
        celsius * 1.8 + 32.0
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: ToFahrenheit,
    }
}

pub fn convert(celsius: f64) -> f64 {
    App.compute(PhantomData::<()>, celsius)
}
```

A function with [`#[cgp_computer]`](./cgp_computer.md) writes such a provider for you. Write it
yourself when the step reads from its context, as the [group page](./index.md#example) shows.

## Forms

```rust
#[cgp_component(Computer)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputDelegate<Input>)]
#[derive_dispatch]
pub trait CanCompute<Code, Input> {
    type Output;

    fn compute(&self, _code: PhantomData<Code>, #[dispatch] input: Input) -> Self::Output;
}
```

Import `CanCompute`, `Computer`, and the key `ComputerComponent` from `cgp::extra::handler`.

- **A provider** usually leaves `Code` generic, as `ToFahrenheit` does, and the table says which
  code it serves.
- **Generic code** asks for the trait with a bound, as `App: CanCompute<(), f64, Output = f64>`.
- **An input that is a reference** can be returned, as `Computer<Code, &'a str>` with the output
  `&'a str`. The component [`ComputerRef`](./computer_ref.md) does not allow that.

### A handler in a field

With [`UseField`](../../fields/use_field.md), a context passes the call on to the value in one of
its fields. Here the `Inner` has a `Computer` of its own:

```rust
use cgp::core::field::impls::UseField;

#[derive(HasField)]
pub struct Outer {
    pub inner: Inner,
}

delegate_components! {
    Outer {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: UseField<Symbol!("inner")>,
    }
}
```

This works for `Computer` and [`AsyncComputer`](./async_computer.md) alone. For another handler
component, write a provider that makes the call.

Source:
[`computer.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/computer.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
