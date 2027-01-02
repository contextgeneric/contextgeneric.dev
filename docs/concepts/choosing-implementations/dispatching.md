---
title: 'Separate code for each enum variant'
sidebar_label: 'Dispatching on enum variants'
sidebar_position: 4
slug: /concepts/dispatching
description: 'Why one match holds the code of every enum variant, how separate implementations replace its arms, and how the compiler still finds a missing variant in Rust.'
---

# Dispatching on enum variants

A drawing program keeps its shapes in an enum, and calculates an area with a `match`:

```rust
use core::f64::consts::PI;

pub struct Circle {
    pub radius: f64,
}

pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

pub enum AnyShape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub fn area(shape: &AnyShape) -> f64 {
    match shape {
        AnyShape::Circle(circle) => PI * circle.radius * circle.radius,
        AnyShape::Rectangle(rectangle) => rectangle.width * rectangle.height,
    }
}
```

The function is short, and the compiler refuses it when a variant is missing. But the code for the
circle exists only inside this `match`. Another enum that has a `Circle` needs the same arm again,
and a program that wants another area for a circle needs another function for all the shapes.

With [Context-Generic Programming (CGP)](/docs/), the code for each shape stands alone. A
[context](/docs/reference/glossary#context) says which code it uses for which shape, and the enum
follows from that.

## One provider for each shape

The operation becomes a component, and each arm of the `match` becomes a
[provider](/docs/reference/glossary#provider) of it:

```rust
#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait CanCalculateArea<Shape> {
    fn area(&self, #[dispatch] shape: &Shape) -> f64;
}

#[cgp_impl(new CircleArea)]
impl AreaCalculator<Circle> {
    fn area(&self, circle: &Circle) -> f64 {
        PI * circle.radius * circle.radius
    }
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator<Rectangle> {
    fn area(&self, rectangle: &Rectangle) -> f64 {
        rectangle.width * rectangle.height
    }
}
```

The trait has the type of the shape as a parameter, so each provider handles one type. Neither
provider names an enum. [`#[derive_dispatch]`](/docs/reference/attributes/derive_dispatch)
says that the component can also take one, and `#[dispatch]` marks the argument that holds it.

## The enum in the wiring

The enum derives [`CgpData`](/docs/reference/derives/derive_cgp_data), which lets other code go
through its variants. The application then names a provider for each shape, and
[`UseDispatch`](/docs/reference/providers/use_dispatch) for the enum:

```rust
use cgp::core::component::UseDispatch;

#[derive(CgpData)]
pub enum AnyShape {
    Circle(Circle),
    Rectangle(Rectangle),
}

pub struct DrawingApp;

delegate_components! {
    DrawingApp {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: CircleArea,
        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.AnyShape: UseDispatch,
    }
}

check_components! {
    DrawingApp {
        AreaCalculatorComponent: [Circle, Rectangle, AnyShape],
    }
}
```

`DrawingApp.area(&shape)` now works for a `Circle`, a `Rectangle`, and an `AnyShape`.

## Two choices

The table chooses a provider by the *type* of the shape, and the compiler makes this choice. For an
`AnyShape`, the type is not enough. Whether it holds a circle is a property of the *value*, which
exists only while the program runs.

`UseDispatch` connects the two. It tests the value for one variant after another, as a `match` does.
When a test succeeds, it takes out the payload and calls the application again with it. The payload
is a `Circle` or a `Rectangle`, so the compiler has already chosen the provider of this second call.
Only the test for the variant is left for the running program.

## Every variant is covered

A `match` without a `_` arm compiles only when it has an arm for each variant. `UseDispatch` keeps
this guarantee by the types. After a test that fails, the value has a type without the variant that
was tried. After the last test, the type has no variants left, and no value of it can exist. The
compiler accepts the end of the search only in this case.

Each variant also needs a provider. If the table had no entry for `Rectangle`, [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) would name it at the check of `AnyShape`:

```text
error[E0277]: [CGP-E001] missing wiring for `@AreaCalculatorComponent.Rectangle` on `DrawingApp`
```

So a new variant without code still fails to compile. Its code goes into a provider and one entry of
the table, and not into an arm of each `match`.

## Other enums and other applications

A floor plan consists of tiles, which are rectangles or triangles. Its application uses the provider
for rectangles again, and only the triangle is new:

```rust
pub struct Triangle {
    pub base: f64,
    pub height: f64,
}

#[cgp_impl(new TriangleArea)]
impl AreaCalculator<Triangle> {
    fn area(&self, triangle: &Triangle) -> f64 {
        triangle.base * triangle.height / 2.0
    }
}

#[derive(CgpData)]
pub enum Tile {
    Rectangle(Rectangle),
    Triangle(Triangle),
}

pub struct FloorApp;

delegate_components! {
    FloorApp {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.Triangle: TriangleArea,
        @AreaCalculatorComponent.Tile: UseDispatch,
    }
}
```

An application can also handle the same enum in another way. A cutting machine cuts each circle from
a square sheet, with a margin that is a setting of the machine. Its table has another provider for
the circle:

```rust
#[cgp_impl(new SheetForCircle)]
impl AreaCalculator<Circle> {
    fn area(&self, #[implicit] margin: f64, circle: &Circle) -> f64 {
        let side = 2.0 * (circle.radius + margin);
        side * side
    }
}

#[derive(HasField)]
pub struct CuttingApp {
    pub margin: f64,
}

delegate_components! {
    CuttingApp {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: SheetForCircle,
        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.AnyShape: UseDispatch,
    }
}
```

`SheetForCircle` reads the margin from the application. With a `match`, `area` would need one more
parameter for it, and every caller would have to pass it.

## Other ways to divide the work

`UseDispatch` chooses by the type of the payload, and sends it to the wiring of a context. Other
cases need another form:

| The case | The form |
| --- | --- |
| One function handles one enum | A `match` |
| Each shape has the same code in every application | [`#[cgp_auto_dispatch]`](/docs/reference/macros/cgp_auto_dispatch) on a plain trait, without a table |
| The code needs the name of the variant | [`MatchWithFieldHandlers`](/docs/reference/providers/dispatch/match_with_field_handlers) |
| Two variants have the same payload type, and need different code | [`MatchWithHandlers`](/docs/reference/providers/dispatch/match_with_handlers), with a list of the variants |
| One provider handles several variants, as a smaller enum | [`DowncastAndHandle`](/docs/reference/providers/dispatch/downcast_and_handle) in such a list |

The last three are [dispatch combinators](/docs/reference/handlers/dispatch). They test the variants
in the same way, and are written for the components of [handlers](../generic-data/handlers.md).

## The limits

- **A variant holds one value without a name, or nothing.** A variant such as
  `Circle { radius: f64 }` has to become a struct and a `Circle(Circle)`, as above.
- **Every variant gives the same type of result.** The area is an `f64` for each shape. A `match`
  has the same limit.
- **An enum that contains itself needs one provider for a fixed application.** An example is a
  variant `Group(Vec<AnyShape>)`, whose provider calls the application for each shape in the group.
  Written for every context, the provider and the enum require each other, and the compiler stops
  with an overflow (`E0275`). Written for `DrawingApp` alone, it compiles.

## Where to go next

- [Enum dispatch](/docs/reference/enum-dispatch) in the reference says when to use these constructs,
  and has a page for each of them.
- [Extensible variants](../generic-data/extensible-variants.md) explains how code can test the
  variants of an enum that it does not name.
- [Choosing a provider at runtime](./runtime-choice.md) is about a choice by a configuration file,
  and not by a value.
- *In practice:* the [expression interpreter](/docs/projects/cgp-examples/expression) evaluates an
  enum of expressions, which contains itself.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
