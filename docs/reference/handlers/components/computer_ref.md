---
title: 'ComputerRef — compute from a borrow'
description: 'The CGP component for a synchronous step that only reads its input, when a Computer can serve it, and why its output cannot borrow from the input.'
sidebar_label: 'ComputerRef'
sidebar_position: 6
slug: /reference/components/handler/computer_ref
---

# `ComputerRef`

`ComputerRef` is a [`Computer`](./computer.md) that borrows its input, among the [handler
components](./index.md) of [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::extra::handler::{CanComputeRef, ComputerRef, ComputerRefComponent};
use cgp::prelude::*;

#[cgp_impl(new Average)]
impl<Code> ComputerRef<Code, [f64]> {
    type Output = f64;

    fn compute_ref(&self, _code: PhantomData<Code>, readings: &[f64]) -> f64 {
        readings.iter().sum::<f64>() / readings.len() as f64
    }
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerRefComponent: Average,
    }
}

pub fn average(readings: &Vec<f64>) -> f64 {
    App.compute_ref(PhantomData::<()>, readings.as_slice())
}
```

The provider only borrows the readings, so the caller keeps them.

## Forms

```rust
#[cgp_component(ComputerRef)]
#[prefix(@cgp.extra.handler in DefaultNamespace)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputDelegate<Input>)]
#[derive_dispatch]
pub trait CanComputeRef<Code, Input: ?Sized> {
    type Output;

    fn compute_ref(&self, _code: PhantomData<Code>, #[dispatch] input: &Input) -> Self::Output;
}
```

Import the two traits and the key from `cgp::extra::handler`. `Input` is the type behind the
reference, and can be a `str` or a slice.

**The output cannot borrow from the input.** `Output` is one type for every call, and a borrow would
have another lifetime in each. Return an owned value, or use a [`Computer`](./computer.md#forms)
that takes the reference as its input. The other three components for a borrowed input have the same
limit.

### From a `Computer`

A `Computer` can serve here when its input is a reference, of any lifetime. A function with
[`#[cgp_computer]`](./cgp_computer.md#the-components-that-it-serves) and a parameter such as
`&[f64]` can be named in the table directly. Name one that you wrote yourself as
`PromoteComputer<P>`. A provider over an owned `f64` cannot serve, and
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says so:

```text
`Calibrate` implements `Computer` only with `Input = f64`, not `Input = &f64`
```

### As a `Computer`

[`PromoteRef<Average>`](../combinators/promote_ref.md) makes a `Computer` of the provider. It
accepts each owned input that dereferences to the type, here a `Vec<f64>`.

Source:
[`computer.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/components/computer.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
