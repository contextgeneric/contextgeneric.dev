---
title: '#[cgp_provider] and #[cgp_new_provider]'
description: 'Write a CGP provider in the form that other macros generate: an impl of the provider trait, with the context as a parameter in place of self.'
sidebar_label: '#[cgp_provider] & #[cgp_new_provider]'
sidebar_position: 3
slug: /reference/macros/cgp_provider
---

# `#[cgp_provider]` and `#[cgp_new_provider]`

These two macros write a [provider](./index.md) of [Context-Generic Programming (CGP)](/docs/) as an
impl of the provider trait itself. [`#[cgp_impl]`](./cgp_impl.md) generates this form, and is the
one to write. You meet `#[cgp_provider]` in older code and in the crates of CGP.

```rust
pub struct RectangleArea;

#[cgp_provider]
impl<Context> AreaCalculator<Context> for RectangleArea
where
    Context: HasDimensions,
{
    fn area(context: &Context) -> f64 {
        context.width() * context.height()
    }
}
```

The type that the method is called on is the parameter `Context`, and `Self` is the provider.
`HasDimensions` is a trait with the methods `width` and `height`.

## Forms

The header is an ordinary impl of the provider trait. Its first type argument is the
[context](/docs/reference/glossary#context), and each method takes the context in place of `self`.

### The key

The macro needs the [key](/docs/reference/glossary#component-marker) of the component. It adds
`Component` to the name of the provider trait, so `AreaCalculatorComponent` has to be [in
scope](./cgp_impl.md#importing-the-component-key). Name the key in the attribute when the component
gives it another name:

```rust
#[cgp_component {
    provider: AreaCalculator,
    name: AreaComponent,
}]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

pub struct UnitArea;

#[cgp_provider(AreaComponent)]
impl<Context> AreaCalculator<Context> for UnitArea {
    fn area(_context: &Context) -> f64 {
        1.0
    }
}
```

### `#[cgp_new_provider]`

This macro takes the same input, and also declares the struct:

```rust
#[cgp_new_provider]
impl<Context, Inner> AreaCalculator<Context> for ScaledArea<Inner>
where
    Context: HasScale,
    Inner: AreaCalculator<Context>,
{
    fn area(context: &Context) -> f64 {
        Inner::area(context) * context.scale() * context.scale()
    }
}
```

The struct follows from the parameters of the provider, as with `new` in `#[cgp_impl]`:

| Provider | Struct |
| --- | --- |
| `RectangleArea` | `pub struct RectangleArea;` |
| `ScaledArea<Inner>` | `pub struct ScaledArea<Inner>(pub PhantomData<Inner>);` |
| `Both<A, B>` | `pub struct Both<A, B>(pub PhantomData<(A, B)>);` |
| `Borrowed<'a>` | `pub struct Borrowed<'a>(pub PhantomData<Life<'a>>);`, with [`Life`](../type-level/life.md) |

For a default, a const parameter, or an unsized parameter, declare the struct yourself and use
`#[cgp_provider]`.

## Expansion

The impl stays as it is. The macro adds an impl of the marker trait
[`IsProviderFor`](../checking/is_provider_for.md) with the same bounds, through which the compiler
can name a bound that a context does not satisfy. `ScaledArea` gives:

```rust
impl<Context, Inner> IsProviderFor<AreaCalculatorComponent, Context, ()> for ScaledArea<Inner>
where
    Context: HasScale,
    Inner: IsProviderFor<AreaCalculatorComponent, Context, ()> + AreaCalculator<Context>,
{}

pub struct ScaledArea<Inner>(pub ::core::marker::PhantomData<Inner>);
```

The bound on `Inner` has gained an `IsProviderFor` of its own. So an error can also name what the
inner provider lacks. The [last argument](./cgp_component.md#the-provider-trait) holds the other
parameters of the provider trait.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), both macros
take:

```text
CgpProviderArgs -> ComponentType?

ComponentType   -> Type
```

## Errors

**A constant of the provider.** `Self::LIMIT` in such an impl fails with `E0034`,
`multiple applicable items in scope`. The provider has the constant of the provider trait, and also
that of the consumer trait. Name the trait, as `<Self as RateLimiter<Context>>::LIMIT`. In
`#[cgp_impl]`, `Self::LIMIT` works.

**A key of another component.** The macro does not compare the key with the trait, so the error is
about a trait that you did not write:

```text
error[E0277]: the trait bound `UnitArea: IsProviderFor<AreaCalculatorComponent, Context>` is not satisfied
```

The message names the right key. Write that one, or leave the argument out.

**A component with a lifetime, behind two wrappers.** This is an open bug. For a component such as
`HasReference<'a, T>`, the bound on `Inner` does not gain the `IsProviderFor` shown above. With
`Wrap<Wrap<ReadName>>` in a table, the error of the compiler then stops at `Wrap<ReadName>`, and
does not say what `ReadName` lacks. [`cargo cgp check`](/docs/tooling/cargo-cgp/check) names it:

```text
error[E0277]: [CGP-E001] missing field `name` on `App`
```

**`new` in the attribute.** `#[cgp_provider(new RectangleArea)]` fails with `unexpected token`. Use
`#[cgp_new_provider]`.

Source:
[`cgp_provider/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_provider)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
