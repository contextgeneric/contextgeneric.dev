---
title: 'UseInputDelegate — dispatch in older code'
description: 'The older CGP provider that chooses a handler by the type of its input, from a table of its own, how to read it, and the entries that replace it.'
sidebar_label: 'UseInputDelegate'
sidebar_position: 14
slug: /reference/providers/handler/use_input_delegate
---

# `UseInputDelegate`

`UseInputDelegate<Table>` is a [combinator](./index.md) of [Context-Generic Programming
(CGP)](/docs/) that looks up the step for the type of the input in a table of its own. Existing code
uses it, and new code writes [longer paths](#replacing-it) in its place.

```rust
use cgp::extra::handler::{CanCompute, ComputerComponent, UseInputDelegate};
use cgp::prelude::*;

#[cgp_computer]
pub fn show_degrees(degrees: f64) -> String {
    format!("{degrees:.1}°")
}

#[cgp_computer]
pub fn show_rain(rain: bool) -> String {
    if rain { "rain" } else { "dry" }.to_owned()
}

pub struct App;

delegate_components! {
    App {
        ComputerComponent: UseInputDelegate<new DisplayTable {
            f64: ShowDegrees,
            bool: ShowRain,
        }>,
    }
}
```

`App.compute(PhantomData::<()>, 21.5)` uses `ShowDegrees`, and
`App.compute(PhantomData::<()>, true)` uses `ShowRain`.

## Forms

```rust
pub struct UseInputDelegate<Components>(pub PhantomData<Components>);
```

It serves every [handler component](../components/index.md) with an input. Each of them has the
attribute [`#[derive_delegate(UseInputDelegate<Input>)]`](../../wiring/derive_delegate.md), which
generates the lookup. [`UseDelegate`](../../wiring/use_delegate.md) does the same with the code of a
handler in place of the input. Older tables nest the two.

A [check](../../checking/check_components.md) reports an input without an entry as
``missing entry for `bool` in provider `DisplayTable` ``.

## Replacing it

Move the entries into the table of the context. The path of each has the code of the computation
and then the input, and `<Code> Code` stands for any code:

```rust
delegate_components! {
    App {
        open ComputerComponent;

        @ComputerComponent.<Code> Code.f64: ShowDegrees,
        @ComputerComponent.<Code> Code.bool: ShowRain,
    }
}
```

In a context that joins `DefaultNamespace`, leave out `open`, and write the paths as
[`@cgp.extra.handler.ComputerComponent.<Code> Code.f64`](../components/index.md#several-computations).

Source:
[`types.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-handler/src/types.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
