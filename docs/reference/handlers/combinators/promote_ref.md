---
title: 'PromoteRef — owned and borrowed inputs'
description: 'The CGP provider that lets a step with a borrowed input take an owned one, such as a String for a str, and a step over a reference serve a borrowed call.'
sidebar_label: 'PromoteRef'
sidebar_position: 6
slug: /reference/providers/handler/promote_ref
---

# `PromoteRef`

`PromoteRef` lets a step that borrows its input stand where the input is owned, and the reverse. It
is a single promotion among the [combinators](./index.md) of [Context-Generic Programming
(CGP)](/docs/). Here it puts a [`ComputerRef`](../components/computer_ref.md) into a chain, which
hands an owned value from step to step:

```rust
use cgp::extra::handler::{
    CanCompute, ComputerComponent, ComputerRef, ComputerRefComponent, PipeHandlers, PromoteRef,
};
use cgp::prelude::*;

#[cgp_computer]
pub fn split_readings(text: String) -> Vec<f64> {
    text.split_whitespace().filter_map(|word| word.parse().ok()).collect()
}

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

        @cgp.extra.handler.ComputerComponent:
            PipeHandlers<Product![SplitReadings, PromoteRef<Average>]>,
    }
}

pub fn average(text: String) -> f64 {
    App.compute(PhantomData::<()>, text)
}
```

`PromoteRef<Average>` takes the `Vec<f64>`, and gives `Average` a `&[f64]`.

## Forms

```rust
pub struct PromoteRef<Provider>(pub PhantomData<Provider>);
```

It works in both directions, and the component that the table asks for decides which one.

### To an owned input

The input of the new step is any type that
[dereferences](https://doc.rust-lang.org/std/ops/trait.Deref.html) to the type behind the
reference. For a step over `str`, this is a `String`, a `Box<str>`, an `Arc<str>`, or a `&str`. A
type that has no `Deref`, such as an `f64` or an array, does not work. Each kind of step keeps its
kind:

| It serves | `P` has to be |
| --- | --- |
| [`Computer`](../components/computer.md) | A [`ComputerRef`](../components/computer_ref.md) |
| [`TryComputer`](../components/try_computer.md) | A [`TryComputerRef`](../components/try_computer_ref.md) |
| [`AsyncComputer`](../components/async_computer.md) | An [`AsyncComputerRef`](../components/async_computer_ref.md) |
| [`Handler`](../components/handler.md) | A [`HandlerRef`](../components/handler_ref.md) |

For another kind, put a second promotion around it. `PromoteComputer<PromoteRef<Average>>` can be a
`Handler`.

### To a borrowed input

The same table holds from right to left. `PromoteRef<P>` is a `ComputerRef` if `P` is a `Computer`
whose input is a reference, of any lifetime. The page of
[`ComputerRef`](../components/computer_ref.md#from-a-computer) has the conditions, and
[`PipeHandlers`](./pipe_handlers.md#a-borrowed-input) a chain with a borrowed input. The
[bundles](./index.md#bundles-and-single-promotions) include this direction.

Source:
[`promote_ref.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/providers/promote_ref.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
