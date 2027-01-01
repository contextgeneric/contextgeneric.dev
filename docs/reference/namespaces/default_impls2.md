---
title: 'DefaultImpls2 — a default for a pair of types'
description: 'The table in which CGP providers register as the default for a pair of types, for a component with two type parameters such as a conversion.'
sidebar_label: 'DefaultImpls2'
sidebar_position: 6
slug: /reference/traits/namespace/default_impls2
---

# `DefaultImpls2`

`DefaultImpls2` holds default [providers](/docs/reference/glossary#provider) for pairs of types, for
a component of [Context-Generic Programming (CGP)](/docs/) with two type parameters. It works as
[`DefaultImpls1`](./default_impls1.md) does for single types, in a table or a
[namespace](./index.md).

```rust
use cgp::core::component::DefaultImpls2;
use cgp::prelude::*;

#[cgp_component(Converter)]
pub trait CanConvert<Source, Target> {
    fn convert(&self, value: &Source) -> Target;
}

#[cgp_impl(new ConvertLength)]
#[default_impl(String in DefaultImpls2<ConverterComponent, usize>)]
impl Converter<String, usize> {
    fn convert(&self, value: &String) -> usize {
        value.len()
    }
}

pub struct App;

delegate_components! {
    App {
        open ConverterComponent;

        for <Source, Provider> in DefaultImpls2<ConverterComponent, usize> {
            @ConverterComponent.Source.usize: Provider,
        }
    }
}
```

The loop copies every default whose second type is `usize`. Write one loop for each second type.

## Forms

```rust
pub trait DefaultImpls2<Component, T2, Components> {
    type Delegate;
}
```

The trait comes from `cgp::core::component`. The first type of the pair implements it, here
`String`, and `T2` is the second. `T2` needs a known size, so
`DefaultImpls2<ConverterComponent, str>` fails with `E0277`. CGP itself registers nothing in this
trait.

Source:
[`namespaces.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/namespaces.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
