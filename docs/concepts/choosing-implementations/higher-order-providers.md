---
title: 'Compose providers that take other providers'
sidebar_label: 'Higher-order providers'
sidebar_position: 2
slug: /concepts/higher-order-providers
description: 'How a provider takes another provider as a parameter, so a wrapper such as scaling reuses one body with different inner calculations.'
---

# Higher-order providers

A drawing program stores its shapes at a small size, and shows them larger. The area of a scaled
shape is the area of the shape, multiplied by the square of the scale. This holds for a rectangle as
well as for a circle, so one piece of code should be enough for both.

In [Context-Generic Programming (CGP)](/docs/), a [provider](/docs/reference/glossary#provider) can
take another provider as a type parameter, and leave a part of its work to it. Such a provider is
called a **higher-order provider**.

## Wrapping a provider

`ScaledArea` asks its parameter `Inner` for the area, and scales the result:

```rust
#[cgp_impl(new ScaledArea<Inner>)]
#[use_provider(Inner: AreaCalculator)]
impl<Inner> AreaCalculator {
    fn area(&self, #[implicit] scale: f64) -> f64 {
        let base = Inner::area(self);
        base * scale * scale
    }
}
```

Inside `ScaledArea<Inner>`, the call to `Inner::area(self)` calculates the base area using the
same context that the wrapper received. The wrapper then reads `scale` from that context and
applies the scaling. Its bound on `Inner` ensures that the selected provider can perform the base
calculation for this context.

Wiring chooses the combination for each context. A rectangle and a circle can reuse the wrapper
with different inner providers:

```rust
delegate_components! { ScaledRectangle { AreaCalculatorComponent: ScaledArea<RectangleArea> } }
delegate_components! { ScaledCircle    { AreaCalculatorComponent: ScaledArea<CircleArea>    } }
```

Both wired types carry their shape data and a scale factor. They must satisfy the scaling wrapper's
field requirement as well as the inner calculation's requirements: dimensions for `RectangleArea`,
or a radius for `CircleArea`. The wrapper is the same for both.

All of these choices are expressed through types, so the program stores no inner provider value
and performs no runtime provider lookup. The calculations themselves still run as ordinary method
calls, with their final machine code depending on inlining and other compiler optimizations.

## Inner-provider bounds

An inner-provider bound must identify the context on which the provider operates. The
[consumer/provider split](../core-ideas/consumer-and-provider-traits.md) gives `AreaCalculator` a leading
context parameter. Inside `#[cgp_impl]`, `Self` names that context, so the explicit bound is
`Inner: AreaCalculator<Self>`:

```rust
#[cgp_impl(new ScaledArea<Inner>)]
impl<Inner> AreaCalculator
where
    Inner: AreaCalculator<Self>,
{
    fn area(&self, #[implicit] scale: f64) -> f64 {
        Inner::area(self) * scale * scale
    }
}
```

The first example uses [`#[use_provider]`](/docs/reference/attributes/use_provider) to write the
same requirement more briefly. Given `Inner: AreaCalculator`, the attribute inserts the context
argument and adds the completed bound to the implementation's `where` clause. This is the preferred
form for declaring an inner-provider dependency.

With the bound in place, the method still calls `Inner::area(self)` explicitly. The attribute
supplies the requirement for that call without rewriting the call itself. Using `self.area()`
would ask the context's consumer trait for an implementation, which may lead back to the wrapper
rather than to `Inner`.

A provider can take several others, and the attribute then has a list. This one is for a shape that
consists of two parts:

```rust
#[cgp_impl(new SumOfAreas<First, Second>)]
#[use_provider(First: AreaCalculator, Second: AreaCalculator)]
impl<First, Second> AreaCalculator {
    fn area(&self) -> f64 {
        First::area(self) + Second::area(self)
    }
}
```

## Composition without a context to name

A type alias can name a provider composition before any context uses it:

```rust
pub type ScaledScaledRectangleArea = ScaledArea<ScaledArea<RectangleArea>>;
```

This alias can exist without bounds because the requirements belong to the providers' trait
implementations, rather than their struct declarations. A library can therefore give the composition
a name, publish it, and wrap it again before any application chooses a context for it.

Naming the composition does not prove that a context can use it, and neither does a wiring entry
alone. That proof comes only at a use or an explicit check, and here it requires the dimensions read
by `RectangleArea` and the `scale` field read by both wrappers. Because both layers read the same
scale, they apply its square twice: a base area of `12` with scale `2` becomes `192`.

## Falling back to the context's wiring

[`UseContext`](/docs/reference/providers/use_context) lets an inner step use the context's existing
consumer-trait implementation. A default type parameter makes that the wrapper's behavior unless
the wiring names another provider.

A collection provides a useful case for this default: calculating its total area can ask the
context to measure each element. Here the context represents an application, and the shapes are
separate values, unlike the shape contexts in the scaling example. The provider trait
`ShapeAreaCalculator<Context, Shape>` expresses this separation:

```rust
pub struct SumAreas<Inner = UseContext>(pub PhantomData<Inner>);

#[cgp_impl(SumAreas<Inner>)]
#[use_provider(Inner: ShapeAreaCalculator<Shape>)]
impl<Shape, Inner> ShapeAreaCalculator<Vec<Shape>> {
    fn shape_area(&self, shapes: &Vec<Shape>) -> f64 {
        shapes.iter().map(|shape| Inner::shape_area(self, shape)).sum()
    }
}
```

Omitting the argument makes `SumAreas` stand for `SumAreas<UseContext>`. Each iteration then asks
the context for the element's area before adding it to the total. Wiring can select the rectangle
calculation once and use the summing provider for vectors:

```rust
delegate_components! {
    App {
        open ShapeAreaCalculatorComponent;

        @ShapeAreaCalculatorComponent.Rectangle: RectangleArea,
        @ShapeAreaCalculatorComponent.<Shape> Vec<Shape>: SumAreas,
    }
}
```

With `open ShapeAreaCalculatorComponent;`, the shape parameter determines the provider. A request
for `Vec<Rectangle>` reaches `SumAreas`, whose inner requests are for `Rectangle` and therefore
reach `RectangleArea`. The collection calculation can use `UseContext` safely here because each
inner lookup asks for a different trait instance from the one being computed.

To choose a different element calculation for this sum alone, the table can name
`SumAreas<AnotherCalculator>`. That inner step calls `AnotherCalculator` directly, while continuing
to pass the original context. The context must therefore meet that provider's requirements too.

To give the parameter its `UseContext` default, declare the provider struct explicitly, as above.
The `#[cgp_impl(SumAreas<Inner>)]` block then implements that existing struct, because the `new`
form would declare a provider without the default.

## A provider carried by a value

A provider can also be a type parameter of something other than a provider. A value type can carry
its calculator in its type, so the value fixes how it is measured wherever it goes:

```rust
pub struct Measured<Calculator, Shape> {
    pub shape: Shape,
    pub calculator: PhantomData<Calculator>,
}

#[cgp_fn]
#[use_provider(Calculator: ShapeAreaCalculator<Shape>)]
pub fn measured_area<Calculator, Shape>(&self, measured: &Measured<Calculator, Shape>) -> f64 {
    Calculator::shape_area(self, &measured.shape)
}
```

A [`#[cgp_fn]`](/docs/reference/macros/cgp_fn) function binds and calls the provider the same way a
higher-order provider does, though the trait it generates is not itself a provider.
`#[use_provider]` completes the bound to `Calculator: ShapeAreaCalculator<Self, Shape>`, and the body
calls the provider explicitly with the context. A `Measured<RectangleArea, Rectangle>` therefore uses
`RectangleArea` whichever context calls `measured_area` on it, regardless of that context's own
wiring, while the context must still meet the provider's requirements.

Carrying the choice in a value's type suits data that must keep one implementation across contexts.
Each choice the value fixes adds a type parameter, though, so a value that fixes several becomes
harder to write than one that leaves them to its context.

## Other generic providers

A generic provider is higher-order when its parameter represents a provider used to perform work.
Other parameters may select data, field names, or configuration. This getter uses `Tag` as a field
name:

```rust
#[cgp_impl(new GetName<Tag>)]
impl<Tag> NameGetter
where
    Self: HasField<Tag, Value = String>,
{
    fn name(&self) -> &str {
        self.get_field(PhantomData::<Tag>)
    }
}
```

Here `Tag` identifies the `String` field the context must supply. The getter uses it to select
data, without calling it or requiring a provider-trait implementation. `ScaledArea` uses its
parameter differently: `Inner` supplies a calculation, so the wrapper both constrains it with a
provider-trait bound and invokes it.

## The limits of a wrapper

- **`UseContext` must not lead back to the same wrapper.** If a wrapper asks the context for the
  very calculation that the context gave to the wrapper, the compiler finds a cycle. `SumAreas`
  avoids this, because it asks for the area of an element and not of the list.
- **An error can come from any layer.** `ScaledArea<RectangleArea>` fails for a missing scale and
  for a missing width.
  [`#[check_providers]`](../core-ideas/check-traits.md#checking-each-provider-layer) checks the
  layers one by one.
- **Each parameter is one more choice for the person who writes the table.** When only one inner
  provider makes sense, call it in the code, and leave the parameter out.

## Where to go next

- [`#[use_provider]`](/docs/reference/attributes/use_provider) and
  [`UseContext`](/docs/reference/providers/use_context) in the reference have the exact rules.
- [Handlers](../generic-data/handlers.md) chains steps with providers that take a whole list of
  others.
- [Aggregate providers](../sharing-wiring/aggregate-providers.md) combines providers for several
  components.
- *Comparison:* [Policy-based design](/docs/comparisons/policy-based-design) sets these providers
  beside the template parameters of C++, and [ML modules](/docs/comparisons/ml-modules) beside
  functors.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
