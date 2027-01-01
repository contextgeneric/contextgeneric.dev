---
title: 'Wiring: a table of providers for a type'
description: 'How a Rust type chooses the implementation of each of its traits in one table: delegate_components!, tables that several types share, and ready providers.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Wiring

A type chooses a [provider](/docs/reference/glossary#provider) for each of its
[components](/docs/reference/glossary#component) in a table, which is called its wiring. This is
how [Context-Generic Programming (CGP)](/docs/) makes trait implementations pluggable: with another
entry, the type has another implementation.

## Example

A program for floor plans needs the area of each shape, and prints it. Both are components:

```rust
use core::f64::consts::PI;

use cgp::prelude::*;

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

pub struct Circle {
    pub radius: f64,
}

#[cgp_component(AreaCalculator)]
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
        PI * shape.radius * shape.radius
    }
}

#[cgp_component(AreaFormatter)]
pub trait CanFormatArea {
    fn format_area(&self, area: f64) -> String;
}

#[cgp_impl(new FormatRounded)]
impl AreaFormatter {
    fn format_area(&self, area: f64) -> String {
        format!("{area:.1} m²")
    }
}
```

The table of `Planner` names one provider for the format, and a provider for each shape:

```rust
pub struct Planner;

delegate_components! {
    Planner {
        open AreaCalculatorComponent;

        AreaFormatterComponent: FormatRounded,

        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.Circle: CircleArea,
    }
}
```

`Planner.area(&Circle { radius: 1.0 })` now runs `CircleArea`, and `Planner.format_area(3.14159)`
returns `"3.1 m²"`. The `open` statement and the `@` in front of an entry choose a provider by a
type parameter of the trait, here the shape.

## How a lookup ends

An entry has a key on its left side, and a provider on its right. Both are types, so the compiler
does the lookup, and the program calls the provider directly. [Type-level
tables](/docs/concepts/type-level-tables) builds such a table in plain Rust. To write tables step by
step, follow the [Static Dispatch tutorial](/docs/tutorials/area-calculation/static-dispatch), or
the [storage tutorial](/docs/tutorials/storage-backend), which gives a test a backend of its own.

The value of an entry can also lead to another place. The compiler follows it until it finds a
provider with the method:

| The entry leads to | The lookup goes on |
| --- | --- |
| A provider with an implementation | It ends here, and this implementation runs |
| A type with a table of its own | At the same key in that table |
| A path, as behind `open` | At this path in the same table |
| [`UseContext`](./use_context.md) | From the start, with the trait on the context itself |

## A table that several types share

`new` declares a struct for a table. Such a table is a provider as well, and it is called an
[aggregate provider](/docs/reference/glossary#aggregate-provider):

```rust
delegate_components! {
    new PlanComponents {
        open AreaCalculatorComponent;

        AreaFormatterComponent: FormatRounded,

        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.Circle: CircleArea,
    }
}
```

Each application names it for the components that it wants from there. `Estimator` takes both, and
`Exporter` has a format of its own:

```rust
#[cgp_impl(new FormatExact)]
impl AreaFormatter {
    fn format_area(&self, area: f64) -> String {
        area.to_string()
    }
}

pub struct Estimator;

delegate_components! {
    Estimator {
        [AreaCalculatorComponent, AreaFormatterComponent]: PlanComponents,
    }
}

pub struct Exporter;

delegate_components! {
    Exporter {
        AreaCalculatorComponent: PlanComponents,
        AreaFormatterComponent: FormatExact,
    }
}
```

The `self` of a provider is still the `Estimator` or the `Exporter`, and never `PlanComponents`. So
a field that a provider reads has to be in the application. [Aggregate
providers](/docs/concepts/aggregate-providers) says more about such tables.

## When to use it

A component needs a table, and an ordinary trait needs none. When a single type implements the
trait, and no other type shares the code, write `impl CanFormatArea for Planner` and leave out the
entry. For the components of a table, choose the form by what you have to express:

| You have | Write |
| --- | --- |
| One provider for a component | `AreaFormatterComponent: FormatRounded` |
| One provider for several components | `[FooComponent, BarComponent]: FooBarProvider` |
| A provider for each type of a parameter | [`open`](./delegate_components.md#choosing-a-provider-per-type-the-open-statement) |
| A concrete type for an abstract type | [`type`](./delegate_components.md#the-type-statement) |
| The same entries in several types | A table with [`new`](./delegate_components.md#defining-the-target-at-the-same-time) |
| So many components that the lists of keys get long | A [namespace](../namespaces/index.md) |
| A choice in a configuration file | [`UseDyn`](../runtime-choice/use_dyn.md) |

Some providers come with CGP, and serve in a table in place of your own:

- **The trait's own default methods:** [`UseDefault`](./use_default.md).
- **A wrapper that should call the provider of the context:** [`UseContext`](./use_context.md), as
  the parameter of the wrapper.
- **A getter that reads a field:** [`UseField`](../fields/use_field.md).

## Rules for the group

- **Imports:** `delegate_components!`, `#[derive_delegate]`, and `UseDelegate` are in the prelude.
  `DelegateComponent`, `UseContext`, `UseDefault`, `WithProvider`, and `WithContext` come from
  `cgp::core::component`. The page of each other alias names its module.
- **An entry is not checked where it stands.** If a provider lacks something, or a shared table
  lacks an entry, the table still compiles. Write a
  [`check_components!`](../checking/check_components.md) for each type:

  ```rust
  check_components! {
      Planner {
          AreaFormatterComponent,
          AreaCalculatorComponent: [Rectangle, Circle],
      }
  }
  ```

- **A shared table is checked through the types that use it.** A check of `PlanComponents` itself
  would ask for the fields of a provider in the wrong place.
- **Each key has one entry.** A second one does not replace the first, and fails with `E0119`. So a
  table cannot have an entry for every shape and another one for circles.
- **The type or the key belongs to your crate,** by Rust's [orphan
  rule](/docs/reference/glossary#orphan-rule). You can write a table for `String` with the keys of
  your own components, but not with a path.

## The constructs

You write these in your own code:

| Construct | What it does |
| --- | --- |
| [`delegate_components!`](./delegate_components.md) | Writes the table of a type |
| [`UseContext`](./use_context.md) | Calls the trait on the context itself |
| [`UseDefault`](./use_default.md) | Stands for the default methods of a trait |

These stand behind them, or serve special cases:

| Construct | What it does |
| --- | --- |
| [`DelegateComponent`](./delegate_component.md) | The trait of an entry |
| [`WithProvider`](./with_provider.md) | Turns a general getter or type provider into that of one component |
| [`WithField`](./with_field.md) | Takes the value or the type of a field |
| [`WithFieldRef`](./with_field_ref.md) | Borrows a field as another type |
| [`WithType`](./with_type.md) | Sets an abstract type, as `UseType` does |
| [`WithDelegatedType`](./with_delegated_type.md) | Looks an abstract type up in a table of types |
| [`WithContext`](./with_context.md) | Takes a type or a field that the context has under the component's key |

Older code chooses a provider for each type with these. New code uses `open`:

| Construct | What it does |
| --- | --- |
| [`UseDelegate`](./use_delegate.md) | Takes the provider for a type from a table of its own |
| [`#[derive_delegate]`](./derive_delegate.md) | Gives a component this way of choosing |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
