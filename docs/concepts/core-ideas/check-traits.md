---
title: 'Check wiring where the choice is written'
sidebar_label: 'Checking your wiring'
sidebar_position: 6
slug: /concepts/check-traits
description: 'Why a CGP wiring table compiles with a provider that cannot work, how a check beside the table finds the missing field, and what a check does not prove.'
---

# Checking your wiring

The provider `RectangleArea` needs a width and a height. This `Rectangle` has lost its height, and
its table still names the provider:

```rust
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
}

delegate_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}
```

All of this compiles. In [Context-Generic Programming (CGP)](/docs/), a
[wiring](/docs/reference/glossary#wiring) table only records which provider a type uses. The
compiler looks at what the provider needs when something uses the trait.

The delay has a purpose. Several types can [share a table](../sharing-wiring/aggregate-providers.md)
that is written before any of them exists. But a mistake in a table can then stay hidden for a long
time.

## Where the failure surfaces

The first use is often a method call, and it can be in another file, or in another crate. This is
the error for `rectangle.area()` on stable Rust, shortened:

```text
error[E0599]: the method `area` exists for struct `Rectangle`, but its trait bounds were not satisfied
   |
16 | pub struct Rectangle {
   | -------------------- method `area` not found for this struct because it doesn't satisfy
   |                      `Rectangle: AreaCalculator<Rectangle>` or `Rectangle: CanCalculateArea`
```

The message does not mention the height. The compiler was looking for a method named `area`, and
reports that it found none that it can use. It does not say which requirement of an implementation
has failed.

## Writing a check trait

The compiler says more when it has to prove a bound. Plain Rust can ask for a proof at any place,
with a trait that has the bound as its [supertrait](/docs/reference/glossary#supertrait), and an
empty implementation:

```rust
trait CanUseRectangle: CanCalculateArea {}

impl CanUseRectangle for Rectangle {}
```

The implementation compiles only if `Rectangle` has `CanCalculateArea`. Written beside the table, it
reports the mistake there. The error also names the missing field, since the compiler now has to say
which requirement does not hold.

[`check_components!`](/docs/reference/macros/check_components) writes such checks from a list of
components, so you do not need a trait for each:

```rust
check_components! {
    Rectangle {
        AreaCalculatorComponent,
    }
}
```

Each component has a line of its own, and the error for a component points to this line. It is
shortened here:

```text
error[E0277]: the trait bound `Rectangle: CanUseComponent<AreaCalculatorComponent>` is not satisfied
   |
27 |         AreaCalculatorComponent,
   |         ^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `HasField<Symbol<6, Chars<'h', Chars<'e', Chars<'i', Chars<'g', …>>>>>>`
      is not implemented for `Rectangle`
```

The name of the field stands there letter by letter, because a field name is a type in CGP.

## Reading the errors with cargo-cgp

[`cargo cgp check`](/docs/tooling/cargo-cgp/check) runs the same check, and prints the cause first.
This is its output for the table above, without the source lines:

```text
error[E0277]: [CGP-E001] missing field `height` on `Rectangle`
   = note: root cause: [CGP-E110] missing field `height` on `Rectangle`
           this is required through the dependency chain:
             [CGP-E101] consumer trait impl `CanCalculateArea` for context `Rectangle`
             └─ [CGP-E102] provider trait impl `AreaCalculator` with context `Rectangle` for provider `RectangleArea`
               └─ [CGP-E104] trait impl `ValueGetter<Rectangle, Symbol!("height")>` for `CopyField`
                 └─ [CGP-E104] trait impl `FieldGetter<Rectangle, Symbol!("height")>` for `UseContext`
                   └─ [CGP-E110] missing field `height` on `Rectangle`
   = help: add the field `height` to `Rectangle`
```

The chain reads from the trait to the field. It is useful when the provider that needs something is
several steps away from the table. The tool says the same at a method call, so a missing check costs
you only the place of the error.

`cargo cgp check` leads with the root cause for the classes it recognizes. [Reading the
output](/docs/tooling/cargo-cgp/reading-output#errors-that-pass-through-unchanged) lists the errors
that it passes on unchanged.

## The `IsProviderFor` marker

The compiler finds the field because each provider states its requirements twice. The macro that
writes the provider also implements the empty trait
[`IsProviderFor`](/docs/reference/traits/wiring/is_provider_for) for it, with the same bounds. So
`RectangleArea` is an `IsProviderFor<AreaCalculatorComponent, Rectangle>` only if `Rectangle` has
both fields.

The provider trait has the marker as a supertrait:

```rust
pub trait AreaCalculator<Context>: IsProviderFor<AreaCalculatorComponent, Context, ()> {
    fn area(context: &Context) -> f64;
}
```

Without the marker, the compiler would have two ways to go on from
`RectangleArea: AreaCalculator<Rectangle>`. One is the implementation of the provider, and the other
is the generated one that [reads a
table](./consumer-and-provider-traits.md#how-a-call-finds-its-provider). Where it cannot decide, it
stops there, and does not say what was missing. For the marker there is only one way, which ends at
the field.

`delegate_components!` passes the marker on. It writes an `IsProviderFor` beside each entry, which
holds when that of the chosen provider does. A check therefore works through any number of tables.
You never write the marker yourself.

## Checking each provider layer

A [provider can wrap another one](../choosing-implementations/higher-order-providers.md).
`ScaledArea<Inner>` calculates the area with `Inner`, and multiplies it by the square of a `scale`.
When such a combination fails, the attribute `#[check_providers]` shows which part lacks something.
It checks each provider for one context:

```rust
check_components! {
    #[check_providers(
        RectangleArea,
        ScaledArea<RectangleArea>,
    )]
    Drawing {
        AreaCalculatorComponent,
    }
}
```

If `Drawing` has no `scale`, the error is at the second provider alone. If it has no `height`, the
first one fails. rustc then reports the second as well, because `ScaledArea` needs the area of the
rectangle, and `cargo cgp check` reports the first one only.

The same attribute checks the providers that a program [chooses at
runtime](../choosing-implementations/runtime-choice.md#what-the-compiler-still-checks).

## What a check does not prove

- **It covers only what it names.** A component that is not in the list stays unchecked. One with
  type parameters is checked for the types that you give, such as `AreaCalculatorComponent: Circle`.
- **It is about types, and not about results.** The check is satisfied when `RectangleArea` can run.
  Whether the area is right is a matter for a test.
- **It says nothing about a shared table by itself.** The table has no fields, so a check of it asks
  the wrong type. [Check a type that uses the
  table](../sharing-wiring/aggregate-providers.md#checking-a-bundle-as-a-context).

## Where to go next

- [Checking](/docs/reference/checking) in the reference says which form of a check fits which table.
- [Checking and debugging](/docs/tutorials/area-calculation/checking) is a tutorial that repairs
  such errors step by step.
- [Compile errors](/docs/reference/errors) helps to find the cause of an error that you have.
- *Comparison:* [Dependency injection](/docs/comparisons/dependency-injection) sets a check beside
  the validation that a container does at startup.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
