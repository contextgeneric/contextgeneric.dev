---
title: 'Enum dispatch — code for each variant'
description: 'Send a Rust enum to the implementation for its current variant, without a match: #[derive_dispatch], UseDispatch, and #[cgp_auto_dispatch].'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Enum dispatch

An enum often holds values whose types have implementations of their own. With the constructs on
this page, [Context-Generic Programming (CGP)](/docs/) sends the enum to the implementation for its
current variant, without a `match` in your code.

## Example

`CanCalculateArea` calculates the area of any shape that an application has a
[provider](/docs/reference/glossary#provider) for. `#[derive_dispatch]` and `#[dispatch]` let it
take an enum of shapes as well:

```rust
use cgp::core::component::UseDispatch;
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait CanCalculateArea<Shape> {
    fn calculate_area(&self, #[dispatch] shape: &Shape) -> f64;
}

#[derive(CgpData)]
pub enum AnyShape {
    Circle(Circle),
    Rectangle(Rectangle),
}
```

The application names a provider for each shape, and `UseDispatch` for the enum:

```rust
pub struct App;

delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: CircleArea,
        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.AnyShape: UseDispatch,
    }
}
```

`CircleArea` and `RectangleArea` are ordinary providers, written with
[`#[cgp_impl]`](../components/cgp_impl.md). A call with an `AnyShape` now gives the area of the
shape inside it:

```rust
let shape = AnyShape::Rectangle(Rectangle { width: 2.0, height: 3.0 });
assert_eq!(App.calculate_area(&shape), 6.0);
```

## Choosing by type and by value

Two choices meet in this table. The entries after
[`open`](../wiring/delegate_components.md#choosing-a-provider-per-type-the-open-statement) choose by
the *type* of the shape, which the compiler knows at each call. For an `AnyShape`, the type does not
say enough, because the variant is known only while the program runs. `UseDispatch` makes this
second choice. It looks at the value, takes out the `Circle` or the `Rectangle`, and calls the
application again with it. The entry for that type then decides.

So the entries for the shapes serve both kinds of call. An application that counts the sheet metal
for each shape changes only the entry of the circle:

```rust
delegate_components! {
    CuttingApp {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: SheetArea,
        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.AnyShape: UseDispatch,
    }
}
```

## A trait without wiring

When every application would use the same code for a shape, no component is needed.
[`#[cgp_auto_dispatch]`](./cgp_auto_dispatch.md) stands on a plain trait, and implements it for each
enum whose payloads all have it:

```rust
#[cgp_auto_dispatch]
pub trait HasArea {
    fn area(&self) -> f64;
}

impl HasArea for Circle {
    fn area(&self) -> f64 {
        core::f64::consts::PI * self.radius * self.radius
    }
}

impl HasArea for Rectangle {
    fn area(&self) -> f64 {
        self.width * self.height
    }
}
```

`shape.area()` now works on an `AnyShape` too.

## When to use it

Choose by who decides what happens to a variant:

| The case | Use |
| --- | --- |
| One function handles one enum | A `match` |
| Each payload type has one implementation, for every program | [`#[cgp_auto_dispatch]`](./cgp_auto_dispatch.md) |
| Each application chooses the provider of a payload | [`#[derive_dispatch]`](./derive_dispatch.md) and [`UseDispatch`](./use_dispatch.md) |
| A provider needs the name of the variant, or two variants with one payload type need different code | A [dispatch combinator](../handlers/dispatch/index.md) |
| A configuration file chooses, and not the value | A [runtime choice](../runtime-choice/index.md) |

A `match` checks for missing variants as well, so that check is no reason to change. These
constructs help when several enums share their payload types, or when a new variant should not need
an edit of every function. [Dispatching](/docs/concepts/dispatching) explains the idea behind them.

## Rules for the group

- **The enum derives [`CgpData`](../extensible-data/shapes/derive_cgp_data.md).** Each variant holds
  one value without a name, or nothing. Put the fields of a larger variant into a struct, as in
  `Circle(Circle)`.
- **A variant without fields has the payload `Nil`,** from `cgp::core::field::types`. One entry or
  impl for `Nil` serves all such variants of an enum.
- **Every variant needs an implementation.** A [check](../checking/check_components.md) of the
  enum's entry covers all of them, and the error names the payload without one. The compile-errors
  page [shows the messages](../errors.md#dispatch-on-an-enum).
- **Two variants with the same payload type get the same code,** because the type of the payload
  decides.
- **An enum that borrows,** such as `Token<'a>`, [works by reference only for `'static`
  data](./derive_dispatch.md#errors). Pass it by value.

## The constructs

| Construct | What it does |
| --- | --- |
| [`#[derive_dispatch]`](./derive_dispatch.md) | Lets a component take an enum in the place that `#[dispatch]` marks |
| [`UseDispatch`](./use_dispatch.md) | Wires the enum to the providers of its payloads |
| [`#[cgp_auto_dispatch]`](./cgp_auto_dispatch.md) | Implements a plain trait for every enum whose payloads have it |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
