---
title: 'UseContext — call the context from a wrapper'
description: 'The CGP provider that calls the trait on the context itself, as the default inner provider of a wrapper, and the endless lookup that it can cause.'
sidebar_label: 'UseContext'
sidebar_position: 3
slug: /reference/providers/use_context
---

# `UseContext`

`UseContext` is the [provider](/docs/reference/glossary#provider) of [Context-Generic Programming
(CGP)](/docs/) that calls the trait on the [context](/docs/reference/glossary#context) itself. It
goes back to the [table](./index.md) of the context, for a wrapper that needs another entry from it.

```rust
use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Encoder)]
pub trait CanEncode<Value> {
    fn encode(&self, value: &Value) -> String;
}

#[cgp_impl(new EncodeNumber)]
impl Encoder<u32> {
    fn encode(&self, value: &u32) -> String {
        value.to_string()
    }
}

pub struct EncodeList<ItemEncoder = UseContext>(pub PhantomData<ItemEncoder>);

#[cgp_impl(EncodeList<ItemEncoder>)]
#[use_provider(ItemEncoder: Encoder<Item>)]
impl<Item, ItemEncoder> Encoder<Vec<Item>> {
    fn encode(&self, items: &Vec<Item>) -> String {
        let items: Vec<String> = items
            .iter()
            .map(|item| ItemEncoder::encode(self, item))
            .collect();

        format!("[{}]", items.join(","))
    }
}

pub struct App;

delegate_components! {
    App {
        open EncoderComponent;

        @EncoderComponent.u32: EncodeNumber,
        @EncoderComponent.<Item> Vec<Item>: EncodeList,
    }
}
```

`App.encode(&vec![1, 2])` returns `"[1,2]"`. `EncodeList` names no encoder for the items, so it asks
`App` for the encoder of `u32`. A `Vec<Vec<u32>>` works as well, since `App` has an encoder for its
items too.

## Forms

```rust
pub struct UseContext;
```

Every [component](../components/cgp_component.md) has an impl for `UseContext`. You can name it in
two places:

- **As the default of a parameter,** as in `EncodeList` above. The struct then has to be written by
  hand, because `new` in [`#[cgp_impl]`](../components/cgp_impl.md) writes no default.
- **As the argument of a wrapper in a table,** as `EncodeList<UseContext>`, where the wrapper has no
  default.

`EncodeList<EncodeNumber>` in the table would fix the encoder of the items, whatever `App` has for
them. [Higher-order providers](/docs/concepts/higher-order-providers) explains such wrappers.

Some providers of CGP have `UseContext` as their default as well, such as
[`MatchWithValueHandlers`](../handlers/dispatch/match_with_value_handlers.md). In
[`CopyField`](../fields/copy_field.md) and [`CloneField`](../fields/clone_field.md), it reads a
field of the context. The alias [`WithContext`](./with_context.md) is another provider, and no
longer name for this one.

## Expansion

The impl for `CanEncode`, with readable names:

```rust
impl<Context, Value> Encoder<Context, Value> for UseContext
where
    Context: CanEncode<Value>,
{
    fn encode(context: &Context, value: &Value) -> String {
        <Context as CanEncode<Value>>::encode(context, value)
    }
}
```

An impl of [`IsProviderFor`](../checking/is_provider_for.md) with the same bound stands beside it.

## Errors

**An entry that leads back to itself.** With `@EncoderComponent.u32: UseContext`, `App` would encode
a `u32` by asking `App` how to encode a `u32`. The table compiles, and a
[check](../checking/check_components.md) fails with `E0275`. [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) says why:

```text
error[E0275]: [CGP-E020] the wiring for the consumer trait `CanEncode<u32>` on context `App` never resolves, because the lookup leads back to itself
  = help: wire a provider in place of `UseContext`, which provides `Encoder<u32>` for `App` by requiring `CanEncode<u32>` on `App` again
```

The same happens to a wrapper that calls `UseContext` for the very type that it serves. Name a
provider there.

Source:
[`use_context.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/use_context.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
