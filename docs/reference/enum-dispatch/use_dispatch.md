---
title: 'UseDispatch — an enum in the wiring'
description: 'The CGP provider that takes an enum, finds its current variant, and calls the provider that the context names for the payload.'
sidebar_label: 'UseDispatch'
sidebar_position: 2
slug: /reference/providers/use_dispatch
---

# `UseDispatch`

`UseDispatch` is the provider to name for an enum in a wiring table of [Context-Generic Programming
(CGP)](/docs/). It calls the provider of the variant that the enum holds, as the page on [enum
dispatch](./index.md) shows.

```rust
use cgp::core::component::UseDispatch;

delegate_components! {
    App {
        open AreaCalculatorComponent;

        @AreaCalculatorComponent.Circle: CircleArea,
        @AreaCalculatorComponent.Rectangle: RectangleArea,
        @AreaCalculatorComponent.AnyShape: UseDispatch,
    }
}
```

## Forms

```rust
pub struct UseDispatch<Inner = UseContext>(pub PhantomData<Inner>);
```

- **`UseDispatch`** sends each payload back to the context, through
  [`UseContext`](../wiring/use_context.md). The entry for the payload's type decides, and it can be
  `UseDispatch` again, for an enum in an enum.
- **`UseDispatch<Provider>`** calls one provider for every variant, and needs no entry for the
  payloads:

  ```rust
  #[cgp_impl(new AreaFromTrait)]
  impl<Shape: HasArea> AreaCalculator<Shape> {
      fn calculate_area(&self, shape: &Shape) -> f64 {
          shape.area()
      }
  }

  delegate_components! {
      App {
          open AreaCalculatorComponent;

          @AreaCalculatorComponent.AnyShape: UseDispatch<AreaFromTrait>,
      }
  }
  ```

It works for each component with [`#[derive_dispatch]`](./derive_dispatch.md), which writes the
impl. The [handler components](../handlers/index.md) that take an input have the attribute already,
so an enum can be the input of a handler. In these entries, `Show` is the code that names the
computation, and the input follows it:

```rust
@ComputerComponent.Show.Circle: ShowCircle,
@ComputerComponent.Show.Rectangle: ShowRectangle,
@ComputerComponent.Show.AnyShape: UseDispatch,
```

`UseDispatch` needs the enum itself in the marked place. For a handler whose input is a tuple with
an enum in it, or a reference to an enum, use a [dispatch
combinator](../handlers/dispatch/index.md).

## Errors

**`UseDispatch: AreaCalculator<App, AnyShape>` is not satisfied.** This error says nothing about the
variant. The [next one](./derive_dispatch.md#errors) names the payload that has no provider. When
the payloads' providers disagree on an associated type, that error is an `E0271` with both types.

Source:
[`use_dispatch.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/core/cgp-component/src/providers/use_dispatch.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
