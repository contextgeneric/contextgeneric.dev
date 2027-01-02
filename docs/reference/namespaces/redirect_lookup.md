---
title: 'RedirectLookup — a component at a path'
description: 'The provider behind CGP namespaces and the open statement. It looks a component up at a path in a table, and appears in expansions and errors.'
sidebar_label: 'RedirectLookup'
sidebar_position: 7
slug: /reference/providers/redirect_lookup
---

# `RedirectLookup`

`RedirectLookup<Components, Path>` is the [provider](/docs/reference/glossary#provider) behind the
routes of a [namespace](./index.md) and the `open` statement, in [Context-Generic Programming
(CGP)](/docs/). The macros write it, and you meet it in expansions and errors.

This table opens a component, and has an entry for one type:

```rust
use cgp::prelude::*;

pub struct Circle {
    pub radius: f64,
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

#[cgp_impl(new CircleArea)]
impl AreaCalculator<Circle> {
    fn area(&self, shape: &Circle) -> f64 {
        core::f64::consts::PI * shape.radius * shape.radius
    }
}

pub struct App;

delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: CircleArea,
    }
}
```

The `open` statement stands for the entry `AreaCalculatorComponent: RedirectLookup<App,
Path!(@AreaCalculatorComponent)>`. For a `Circle`, `RedirectLookup` adds the type to this path. It
then looks up `@AreaCalculatorComponent.Circle` in the table of `App`, and calls `CircleArea`.

## Forms

```rust
pub struct RedirectLookup<Components, Path>(pub PhantomData<(Components, Path)>);
```

`Components` is the type whose table has the entry, and `Path` is a [path](./path.md). The struct
comes from `cgp::core::component`.

- **Every type parameter of the trait** goes to the end of the path, in the order of the trait.
  Lifetimes are left out.
- **The whole path is one key.** The compiler looks it up once, and does not go from segment to
  segment. An entry for a shorter path can still answer, because [it covers every longer
  one](./cgp_namespace.md#expansion).

## Expansion

[`#[cgp_component]`](../components/cgp_component.md) writes an impl for each component.
[`ConcatPath`](./concat_path.md) adds the parameters to the path:

```rust
impl<__Context__, Shape, __Components__, __Path__> AreaCalculator<__Context__, Shape>
    for RedirectLookup<__Components__, __Path__>
where
    __Path__: ConcatPath<Path!(@Shape)>,
    __Components__: DelegateComponent<<__Path__ as ConcatPath<Path!(@Shape)>>::Output>,
    <__Components__ as DelegateComponent<
        <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
    >>::Delegate: AreaCalculator<__Context__, Shape>,
{
    fn area(__context__: &__Context__, shape: &Shape) -> f64 {
        <<__Components__ as DelegateComponent<
            <__Path__ as ConcatPath<Path!(@Shape)>>::Output,
        >>::Delegate as AreaCalculator<__Context__, Shape>>::area(__context__, shape)
    }
}
```

Without type parameters, the impl looks up `__Path__` itself. An impl of
[`IsProviderFor`](../checking/is_provider_for.md) does the same lookup, so that a check can name
what the provider lacks.

## Errors

An error that names `RedirectLookup` is about the path. Most often, the table has no entry for it.
rustc prints the path as a list, and [`cargo cgp check`](/docs/tooling/cargo-cgp/check) as you would
write it. With a `Square` that has no entry, a check reports:

```text
error[E0277]: [CGP-E001] missing wiring for `@AreaCalculatorComponent.Square` on `App`
```

Source:
[`redirect_lookup.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/redirect_lookup.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
