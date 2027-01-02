---
title: 'Static dispatch: give one trait several implementations'
sidebar_label: 'Static Dispatch'
sidebar_position: 2
description: 'Hit the coherence error that rejects two blanket impls of one trait, then fix it with components, named providers, wiring, and higher-order providers.'
---

# Static Dispatch

[Context-Generic Functions](/docs/tutorials/area-calculation/context-generic-functions) ended with
one function for the area of every rectangle. Now we add circles, and look for one trait that gives
the area of both.

Rust will reject our first attempt, because two implementations of the trait could overlap. With
[Context-Generic Programming](/docs/) (CGP), each implementation gets a name, and each type chooses
one. At the end, one implementation will wrap another.

We go on in the same file, and need one more import at its top. `rectangle_area` and
`scaled_rectangle_area` stay, and the rest of the last tutorial's code can go:

```rust title="src/main.rs"
use core::f64::consts::PI;

use cgp::prelude::*;
```

## A second shape

A circle has a radius, and its area is a function of the same kind as before:

```rust
#[cgp_fn]
pub fn circle_area(&self, #[implicit] radius: f64) -> f64 {
    PI * radius * radius
}
```

For circles with a scale factor, we need a second version:

```rust
#[cgp_fn]
#[uses(CircleArea)]
pub fn scaled_circle_area(&self, #[implicit] scale_factor: f64) -> f64 {
    self.circle_area() * scale_factor * scale_factor
}
```

This is `scaled_rectangle_area` again, with another function inside. Every further shape would need
such a copy. One trait for the area of all shapes would end this:

```rust
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}
```

Let us try it on five structs. Some have a scale factor, and one also has a position:

```rust
#[derive(HasField)]
pub struct PlainRectangle {
    pub width: f64,
    pub height: f64,
}

#[derive(HasField)]
pub struct ScaledRectangle {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
}

#[derive(HasField)]
pub struct ScaledRectangleIn2dSpace {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
    pub pos_x: f64,
    pub pos_y: f64,
}

#[derive(HasField)]
pub struct PlainCircle {
    pub radius: f64,
}

#[derive(HasField)]
pub struct ScaledCircle {
    pub radius: f64,
    pub scale_factor: f64,
}
```

Each of them implements the trait:

```rust
impl CanCalculateArea for PlainRectangle {
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

impl CanCalculateArea for ScaledRectangle {
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

impl CanCalculateArea for ScaledRectangleIn2dSpace {
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

impl CanCalculateArea for PlainCircle {
    fn area(&self) -> f64 {
        self.circle_area()
    }
}

impl CanCalculateArea for ScaledCircle {
    fn area(&self) -> f64 {
        self.circle_area()
    }
}
```

One function now covers the scaled area of every shape, and the two copies can go:

```rust
#[cgp_fn]
#[uses(CanCalculateArea)]
pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
    self.area() * scale_factor * scale_factor
}
```

It works on every type with an `area` and a `scale_factor`. In exchange, we wrote five
implementations, and the three for rectangles are the same.

## Overlapping implementations

The fields of a struct already decide which area it has. Two [blanket
implementations](/docs/reference/glossary#blanket-implementation) could therefore replace the five,
one for every type with a `rectangle_area`, and one for every type with a `circle_area`:

```rust
impl<Context> CanCalculateArea for Context
where
    Self: RectangleArea,
{
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

impl<Context> CanCalculateArea for Context
where
    Self: CircleArea,
{
    fn area(&self) -> f64 {
        self.circle_area()
    }
}
```

Rust rejects the second one:

```text
error[E0119]: conflicting implementations of trait `CanCalculateArea`
```

The reason is a type like this, which has the fields of both shapes:

```rust
#[derive(HasField)]
pub struct IsThisRectangleOrCircle {
    pub width: f64,
    pub height: f64,
    pub radius: f64,
}
```

Both implementations would cover it, and Rust could not tell which area it has. So it forbids two
implementations that may overlap, even when no such type exists. The rule is called
[coherence](/docs/reference/glossary#coherence), and it guarantees that each type has at most one
implementation of a trait. Here it also keeps us from writing each area only once.

## Named implementations

Coherence forbids a second implementation of a trait for the same type. CGP works within this rule,
because it gives every implementation a type of its own. First, we mark the trait:

```rust
#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}
```

`#[cgp_component]` leaves `CanCalculateArea` as it is, and generates a second trait beside it,
`AreaCalculator`. Callers use the first one, which is called the **consumer trait**. Implementations
are written for the second one, the **provider trait**.

Now the two blanket implementations work, with few changes:

```rust
#[cgp_impl(new RectangleAreaCalculator)]
impl<Context> AreaCalculator for Context
where
    Self: RectangleArea,
{
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

#[cgp_impl(new CircleAreaCalculator)]
impl<Context> AreaCalculator for Context
where
    Self: CircleArea,
{
    fn area(&self) -> f64 {
        self.circle_area()
    }
}
```

They implement `AreaCalculator`, and `#[cgp_impl]` gives each one a name. The word `new` declares
the name as a new type. Such a named implementation is a **provider**. The two have different names,
so they do not conflict, and any number of others can stand beside them.

`#[cgp_impl]` lets us write less. The context can stay unnamed, and `#[uses]` takes the place of the
bound, as in a `#[cgp_fn]`:

```rust
#[cgp_impl(new RectangleAreaCalculator)]
#[uses(RectangleArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

#[cgp_impl(new CircleAreaCalculator)]
#[uses(CircleArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.circle_area()
    }
}
```

This short form is the one to write in your own code. The long one shows what it stands for. A
provider can also read the fields itself, and then needs no other function:

```rust
#[cgp_impl(new RectangleAreaCalculator)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[cgp_impl(new CircleAreaCalculator)]
impl AreaCalculator {
    fn area(&self, #[implicit] radius: f64) -> f64 {
        PI * radius * radius
    }
}
```

All three versions give the same areas. We keep the second one, because the next steps also call
`rectangle_area` and `circle_area` directly.

### Calling a provider

No type has an `area` at this point, since we have removed the implementations of
`CanCalculateArea`. But we can already call a provider by its name:

```rust
let rectangle = PlainRectangle {
    width: 2.0,
    height: 3.0,
};

let area = RectangleAreaCalculator::area(&rectangle);
assert_eq!(area, 6.0);
```

Each call says which implementation it wants. This works even for the struct with the fields of both
shapes, where Rust could not choose:

```rust
let rectangle_or_circle = IsThisRectangleOrCircle {
    width: 2.0,
    height: 3.0,
    radius: 4.0,
};

let rectangle_area = RectangleAreaCalculator::area(&rectangle_or_circle);
assert_eq!(rectangle_area, 6.0);

let circle_area = CircleAreaCalculator::area(&rectangle_or_circle);
assert_eq!(circle_area, 16.0 * PI);
```

### Choosing one provider for a type

A caller that wants an area should not have to choose each time. The type can choose once, by
implementing `CanCalculateArea` with a provider. It is still an ordinary trait, so we can do this by
hand:

```rust
impl CanCalculateArea for PlainRectangle {
    fn area(&self) -> f64 {
        RectangleAreaCalculator::area(self)
    }
}

impl CanCalculateArea for ScaledRectangle {
    fn area(&self) -> f64 {
        RectangleAreaCalculator::area(self)
    }
}

impl CanCalculateArea for ScaledRectangleIn2dSpace {
    fn area(&self) -> f64 {
        RectangleAreaCalculator::area(self)
    }
}

impl CanCalculateArea for PlainCircle {
    fn area(&self) -> f64 {
        CircleAreaCalculator::area(self)
    }
}

impl CanCalculateArea for ScaledCircle {
    fn area(&self) -> f64 {
        CircleAreaCalculator::area(self)
    }
}
```

The struct with both shapes has to choose as well. We treat it as a circle:

```rust
impl CanCalculateArea for IsThisRectangleOrCircle {
    fn area(&self) -> f64 {
        CircleAreaCalculator::area(self)
    }
}
```

Its `area` is now always that of a circle. Rust accepts this, because each type has one
implementation of `CanCalculateArea`. Whoever wants the other area can still name the provider:

```rust
let rectangle_or_circle = IsThisRectangleOrCircle {
    width: 2.0,
    height: 3.0,
    radius: 4.0,
};

let area = rectangle_or_circle.area();
assert_eq!(area, 16.0 * PI);

let rectangle_area = RectangleAreaCalculator::area(&rectangle_or_circle);
assert_eq!(rectangle_area, 6.0);

let circle_area = CircleAreaCalculator::area(&rectangle_or_circle);
assert_eq!(circle_area, 16.0 * PI);
```

The CGP functions work on it too, as they do on any type with the fields:

```rust
let rectangle_area = rectangle_or_circle.rectangle_area();
assert_eq!(rectangle_area, 6.0);

let circle_area = rectangle_or_circle.circle_area();
assert_eq!(circle_area, 16.0 * PI);
```

### The wiring table

The implementations by hand differ only in two names: the type, and the provider that it chooses.
`delegate_components!` writes the rest. Replace the five implementations for the plain and scaled
shapes with these tables:

```rust
delegate_components! {
    PlainRectangle {
        AreaCalculatorComponent: RectangleAreaCalculator,
    }
}

delegate_components! {
    ScaledRectangle {
        AreaCalculatorComponent: RectangleAreaCalculator,
    }
}

delegate_components! {
    ScaledRectangleIn2dSpace {
        AreaCalculatorComponent: RectangleAreaCalculator,
    }
}

delegate_components! {
    PlainCircle {
        AreaCalculatorComponent: CircleAreaCalculator,
    }
}

delegate_components! {
    ScaledCircle {
        AreaCalculatorComponent: CircleAreaCalculator,
    }
}
```

Each block is a **lookup table** of one type. The key `AreaCalculatorComponent` stands for the
trait, and is generated by `#[cgp_component]` from the name of the provider trait. Together, the
tables say this:

| Type | Key | Provider |
|--|--|--|
| `PlainRectangle` | `AreaCalculatorComponent` | `RectangleAreaCalculator` |
| `ScaledRectangle` | `AreaCalculatorComponent` | `RectangleAreaCalculator` |
| `ScaledRectangleIn2dSpace` | `AreaCalculatorComponent` | `RectangleAreaCalculator` |
| `PlainCircle` | `AreaCalculatorComponent` | `CircleAreaCalculator` |
| `ScaledCircle` | `AreaCalculatorComponent` | `CircleAreaCalculator` |

The compiler looks up the provider of a type in its table, and the type then implements the consumer
trait. This is called **wiring**. You can also go on writing an implementation by hand, as we leave
the one of `IsThisRectangleOrCircle`.

Notice that `scaled_area` has not changed, although its trait has become a component:

```rust
#[cgp_fn]
#[uses(CanCalculateArea)]
pub fn scaled_area(&self, #[implicit] scale_factor: f64) -> f64 {
    self.area() * scale_factor * scale_factor
}
```

It requires `CanCalculateArea`, and works the same whether a table or an `impl` provides it. The
provider is the choice of each type, and not of the functions that use the trait.

### What the table costs

A table does the same as the implementations that we wrote by hand. The compiler reads it while it
compiles the program, so a call such as `circle.area()` is a direct call to the provider's function.
The running program has no table, and the call does not go through a vtable. The generated code is
safe Rust. If a type lacks a field that its provider needs, a call of `area` on it does not compile.

## A provider that uses another

The `area` of a scaled shape is still that of the unscaled one, and a caller has to remember
`scaled_area`. We could let `area` itself include the scale factor. This takes two more providers,
each of which calls one of the first two:

```rust
#[cgp_impl(new ScaledRectangleAreaCalculator)]
#[use_provider(RectangleAreaCalculator: AreaCalculator)]
impl AreaCalculator {
    fn area(&self, #[implicit] scale_factor: f64) -> f64 {
        RectangleAreaCalculator::area(self) * scale_factor * scale_factor
    }
}

#[cgp_impl(new ScaledCircleAreaCalculator)]
#[use_provider(CircleAreaCalculator: AreaCalculator)]
impl AreaCalculator {
    fn area(&self, #[implicit] scale_factor: f64) -> f64 {
        CircleAreaCalculator::area(self) * scale_factor * scale_factor
    }
}
```

`#[use_provider]` does for a provider what `#[uses]` does for a trait. It says which provider we
call, and which provider trait this one implements. We do not have to repeat which fields
`RectangleAreaCalculator` reads.

In the tables, two scaled shapes choose the new providers, and the plain ones keep theirs. A table
for `ScaledRectangleIn2dSpace` would change in the same way as that of `ScaledRectangle`:

```rust
delegate_components! {
    PlainRectangle {
        AreaCalculatorComponent:
            RectangleAreaCalculator,
    }
}

delegate_components! {
    ScaledRectangle {
        AreaCalculatorComponent:
            ScaledRectangleAreaCalculator,
    }
}

delegate_components! {
    PlainCircle {
        AreaCalculatorComponent:
            CircleAreaCalculator,
    }
}

delegate_components! {
    ScaledCircle {
        AreaCalculatorComponent:
            ScaledCircleAreaCalculator,
    }
}
```

These four shapes now give their full area through the same method. The function `scaled_area` can
go, since it would apply the scale factor a second time:

```rust
let rectangle = PlainRectangle {
    width: 3.0,
    height: 4.0,
};

assert_eq!(rectangle.area(), 12.0);

let scaled_rectangle = ScaledRectangle {
    scale_factor: 2.0,
    width: 3.0,
    height: 4.0,
};

assert_eq!(scaled_rectangle.area(), 48.0);

let circle = PlainCircle {
    radius: 3.0,
};

assert_eq!(circle.area(), 9.0 * PI);

let scaled_circle = ScaledCircle {
    scale_factor: 2.0,
    radius: 3.0,
};

assert_eq!(scaled_circle.area(), 36.0 * PI);
```

## Higher-order providers

The two scaled providers repeat each other, as the scaled functions did before. They differ only in
the provider that they call. So we make this provider a parameter:

```rust
#[cgp_impl(new ScaledAreaCalculator<InnerCalculator>)]
#[use_provider(InnerCalculator: AreaCalculator)]
impl<InnerCalculator> AreaCalculator {
    fn area(&self, #[implicit] scale_factor: f64) -> f64 {
        InnerCalculator::area(self) * scale_factor * scale_factor
    }
}
```

The body is the same as before. `InnerCalculator` can be any provider of the area, and a provider
that takes another one in this way is a [higher-order
provider](/docs/reference/glossary#higher-order-provider). One such provider serves rectangles and
circles alike:

```rust
delegate_components! {
    ScaledRectangle {
        AreaCalculatorComponent:
            ScaledAreaCalculator<RectangleAreaCalculator>,
    }
}

delegate_components! {
    ScaledCircle {
        AreaCalculatorComponent:
            ScaledAreaCalculator<CircleAreaCalculator>,
    }
}
```

A provider is an ordinary Rust type, so a combination of two can have an alias. These two take the
place of the providers with the same names:

```rust
pub type ScaledRectangleAreaCalculator =
    ScaledAreaCalculator<RectangleAreaCalculator>;

pub type ScaledCircleAreaCalculator =
    ScaledAreaCalculator<CircleAreaCalculator>;
```

A triangle would now need one provider for its area. Its scaled version would be
`ScaledAreaCalculator` around that provider.

## The next step

Every table on this page named a provider that fits its type. In [Checking and
Debugging](/docs/tutorials/area-calculation/checking), we wire a circle to the provider for
rectangles, and find out where Rust reports it.

---

*This page was drafted by the author and revised by an AI agent from the CGP knowledge base. Its
examples were verified by compiling them. See [How AI is used in this
project](/docs/ai/disclaimer#blog-posts-and-tutorials).*
