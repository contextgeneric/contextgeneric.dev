---
title: 'DelegateComponent — an entry of a table'
description: 'The CGP trait behind a wiring table: one impl for each entry, from a key to a provider, how generic code reads it, and why an entry needs a second impl.'
sidebar_label: 'DelegateComponent'
sidebar_position: 2
slug: /reference/traits/wiring/delegate_component
---

# `DelegateComponent`

`DelegateComponent<Key>` is the trait of an entry in a [table](./index.md) of [Context-Generic
Programming (CGP)](/docs/). [`delegate_components!`](./delegate_components.md) writes its impls. You
name the trait yourself in generic code that reads a table:

```rust
use cgp::core::component::DelegateComponent;
use cgp::prelude::*;

pub struct Rectangle;
pub struct Circle;

pub struct RectangleArea;
pub struct CircleArea;

delegate_components! {
    new AreaComponents {
        Rectangle: RectangleArea,
        Circle: CircleArea,
    }
}

pub fn area_provider<Shape>() -> PhantomData<<AreaComponents as DelegateComponent<Shape>>::Delegate>
where
    AreaComponents: DelegateComponent<Shape>,
{
    PhantomData
}
```

`area_provider::<Rectangle>()` has the type `PhantomData<RectangleArea>`.

## Forms

```rust
pub trait DelegateComponent<Key: ?Sized> {
    type Delegate;
}
```

`Self` is the table, and `Delegate` is the value at the key. The bound
`AreaComponents: DelegateComponent<Shape>` asks for an entry. `Delegate` then reads it.

The key decides who reads the entry:

| Key | Read by |
| --- | --- |
| The key of a component | The impl that [`#[cgp_component]`](../components/cgp_component.md#expansion) generates, which gives the type the traits of the component |
| A path, as behind `open` and in a [namespace](../namespaces/index.md) | [`RedirectLookup`](../namespaces/redirect_lookup.md) |
| Any other type, as `Rectangle` above | Your own code, or a provider such as [`UseDelegate`](./use_delegate.md) |

One read gives one value. If this value is a table too, its entry takes another read.

## Expansion

The entry for `Rectangle` is this impl:

```rust
impl DelegateComponent<Rectangle> for AreaComponents {
    type Delegate = RectangleArea;
}
```

A second impl stands beside it, for [`IsProviderFor`](../checking/is_provider_for.md). The page of
[`delegate_components!`](./delegate_components.md#under-the-hood) shows it, and what the other forms
of an entry become.

## Errors

**An entry that you write by hand** lacks the second impl, and the type does not get the trait of
the component. rustc says only that `its trait bounds were not satisfied` (`E0599`). [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) names the cause:

```text
error[E0599]: [CGP-E001] the wiring of `GreeterComponent` on `App` has no `IsProviderFor` impl
  = help: replace the hand-written `DelegateComponent` impl with `delegate_components! { App { GreeterComponent: GreetHello } }`
```

**A key without an entry** gives ``the trait `DelegateComponent<GreeterComponent>` is not
implemented for `App` `` in rustc's output, and ``missing wiring for `GreeterComponent` on `App` ``
in that of `cargo cgp check`.

Source:
[`delegate_component.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/traits/delegate_component.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
