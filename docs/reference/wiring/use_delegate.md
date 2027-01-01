---
title: 'UseDelegate — a second table, in older code'
description: 'The older CGP provider that takes the provider for each type from a table of its own, how to read it in existing code, and the open statement in its place.'
sidebar_label: 'UseDelegate'
sidebar_position: 11
slug: /reference/providers/use_delegate
---

# `UseDelegate`

`UseDelegate<Table>` is a [provider](/docs/reference/glossary#provider) of [Context-Generic
Programming (CGP)](/docs/) that looks up the provider for a type in a [table](./index.md) of its
own. Existing code uses it, and new code uses
[`open`](./delegate_components.md#choosing-a-provider-per-type-the-open-statement) in its place.

```rust
use cgp::prelude::*;

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

pub struct Circle {
    pub radius: f64,
}

#[cgp_component(AreaCalculator)]
#[derive_delegate(UseDelegate<Shape>)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator<Rectangle> {
    fn area(&self, shape: &Rectangle) -> f64 {
        shape.width * shape.height
    }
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
        AreaCalculatorComponent: UseDelegate<new AreaComponents {
            Rectangle: RectangleArea,
            Circle: CircleArea,
        }>,
    }
}
```

For `App.area(&circle)`, `UseDelegate` finds `CircleArea` at the key `Circle` of `AreaComponents`.

## Forms

```rust
pub struct UseDelegate<Components>(pub PhantomData<Components>);
```

`Components` is the inner table. You can declare it in the entry, as above, or in a block of its
own, as `new AreaComponents { .. }`, with the entry `UseDelegate<AreaComponents>`.

The trait needs [`#[derive_delegate(UseDelegate<Shape>)]`](./derive_delegate.md), which generates
the impl and says what the keys of the inner table are. CGP's own components for errors and
[handlers](../handlers/index.md) have this attribute, and the handlers also have
[`UseInputDelegate`](../handlers/combinators/use_input_delegate.md) for their input.

## Replacing it

Move the entries into the table of the context, behind `open`:

```rust
delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.Circle: CircleArea,
    }
}
```

This needs no second table, and no attribute on the trait. Remove the attribute only when no code
uses `UseDelegate` for the component any more. If other crates use your trait, this is a breaking
change for them.

## Errors

**A trait without the attribute.** The table compiles, and a
[check](../checking/check_components.md) fails with `E0277`:

```text
error[E0277]: [CGP-E001] `UseDelegate<AreaComponents>` is not a provider of `AreaCalculator`
```

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) proposes the form with `open` for it.

Source:
[`use_delegate.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/use_delegate.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
