---
title: '#[cgp_producer] — a value from a function'
sidebar_label: '#[cgp_producer]'
sidebar_position: 11
slug: /reference/macros/cgp_producer
description: 'Turn a Rust function without parameters into a step that starts a chain in a CGP wiring table, and what the macro refuses and generates.'
---

# `#[cgp_producer]`

`#[cgp_producer]` turns a function without parameters into a step that a wiring table of
[Context-Generic Programming (CGP)](/docs/) can name. It is the macro for a
[`Producer`](./producer.md), among the [handler components](./index.md).

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
use cgp::prelude::*;

#[cgp_producer]
pub fn freezing_point() -> f64 {
    0.0
}

#[cgp_computer]
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent:
            PipeHandlers<Product![FreezingPoint, ToFahrenheit]>,
    }
}

pub fn frost() -> f64 {
    App.compute(PhantomData::<()>, ())
}
```

## Forms

The provider gets the name of the function in PascalCase, or the one in the argument, as
`#[cgp_producer(Zero)]`. A table can name it for `Producer` and for every component with an input.
There it accepts any input, and ignores it.

**A function that returns `Result<T, E>`** gives a step that can fail, by the same rules as for
[`#[cgp_computer]`](./cgp_computer.md#fallible-functions). The types in the output [have to be
`pub`](./cgp_computer.md#forms) here too.

The function can have nothing that a producer has no place for. The macro refuses these:

| The function has | The error |
| --- | --- |
| A parameter or `self` | `Producer functions cannot have parameters` |
| `async` | `Producer functions cannot be async` |
| Generic parameters | `Producer functions must have empty generic parameters` |
| `impl Trait` as its output | ``Producer functions cannot return `impl Trait` `` |

For a value that comes from the context, write a [`Producer`](./producer.md) yourself.

## Expansion

The macro keeps the function, and adds a provider and a table:

```rust
#[cgp_new_provider]
impl<__Context__, __Code__> Producer<__Context__, __Code__> for FreezingPoint {
    type Output = f64;

    fn produce(_context: &__Context__, _code: PhantomData<__Code__>) -> Self::Output {
        freezing_point()
    }
}

delegate_components! {
    FreezingPoint {
        [
            ComputerComponent,
            ComputerRefComponent,
            TryComputerComponent,
            TryComputerRefComponent,
            AsyncComputerComponent,
            AsyncComputerRefComponent,
            HandlerComponent,
            HandlerRefComponent,
        ]: PromoteProducer<Self>,
    }
}
```

For a `Result<T, E>`, the last name is `PromoteTryProducer`. The macro expands both parts as well.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
CgpProducerArgs -> IDENTIFIER?
```

## Errors

**A `Result` under another name,** such as `anyhow::Result<T>`, is an ordinary value. A chain then
goes on after an `Err`, as the page of
[`#[cgp_computer]`](./cgp_computer.md#errors) explains.

**`expected function, found ..`** (`E0618`) is the error for a function called `_context` or
`_code`, which are names of the macro. Rename it.

Source:
[`cgp_producer/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-extra-core/src/types/cgp_producer)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
