---
title: 'MatchWithFieldHandlers — variants by name'
description: 'The CGP provider that gives one handler the name of each variant with its payload, so that it can tell variants without a payload apart.'
sidebar_label: 'MatchWithFieldHandlers'
sidebar_position: 4
slug: /reference/providers/dispatch/match_with_field_handlers
---

# `MatchWithFieldHandlers`

`MatchWithFieldHandlers` matches an enum, and gives one handler the payload of each variant with the
variant's name. It is one of the [dispatch combinators](./index.md) of [Context-Generic Programming
(CGP)](/docs/).

```rust
use cgp::core::field::traits::StaticString;
use cgp::core::field::types::Field;
use cgp::extra::dispatch::MatchWithFieldHandlers;
use cgp::extra::handler::{CanCompute, ComputerComponent};
use cgp::prelude::*;

#[derive(CgpData)]
pub enum Status {
    Online,
    Offline,
    Delayed(u32),
}

#[cgp_computer]
pub fn status_name<Name: StaticString, Value>(_status: Field<Name, Value>) -> &'static str {
    Name::VALUE
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithFieldHandlers<StatusName>,
    }
}
```

`App.compute(PhantomData::<()>, Status::Offline)` returns `Offline`. `Online` and `Offline` have no
payload, so a handler of the payload alone could not tell them apart.

## Forms

```rust
pub type MatchWithFieldHandlers<Provider = UseContext> =
    UseInputDelegate<MatchWithFieldHandlersInputs<Provider>>;
```

`Provider` gets a [`Field<Name, Value>`](../../type-level/field.md). `Name` is the
[`Symbol!`](../../type-level/symbol.md) of the variant, whose text
[`StaticString`](../../type-level/static_string.md) gives, and the payload is in `.value`. Without
`Provider`, the field goes back to the [context](../../wiring/use_context.md).

- **For a `&Status`,** use `MatchWithFieldHandlersRef<P>`, whose handler gets a
  `Field<Name, &Value>`. It serves `Computer` and `AsyncComputer`. For
  [`ComputerRef`](../components/computer_ref.md), write `PromoteRef<MatchWithFieldHandlersRef<P>>`.
- **For a `&mut Status`,** there is no such form. Write a list for
  [`MatchWithHandlersMut`](./match_with_handlers.md#a-borrowed-enum).
- **For a pair** of the enum and another value, use
  [`MatchFirstWithFieldHandlers`](./match_first_with_handlers.md#one-handler-for-every-variant).

The traits `HasFieldHandlers`, `ToFieldHandlers`, and `MapFieldHandler` make the list of arms from
the enum, with `MapExtractFieldAndHandle`, or with `MapExtractFirstFieldAndHandle` for a pair. Your
code cannot name them, and you may see them in an error.

Source:
[`match_with_field_handlers.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/extra/cgp-dispatch/src/providers/matchers/match_with_field_handlers.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
