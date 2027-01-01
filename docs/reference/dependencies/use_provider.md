---
title: '#[use_provider] — ask for a provider'
description: 'Call another CGP provider by its name: a wrapper that takes an inner provider as a parameter, or a function that uses one certain provider.'
sidebar_label: '#[use_provider]'
sidebar_position: 2
slug: /reference/attributes/use_provider
---

# `#[use_provider]`

`#[use_provider(..)]` lets an implementation in [Context-Generic Programming (CGP)](/docs/) call
another [provider](/docs/reference/glossary#provider) by its name. It states a
[need](./index.md#the-context-and-the-inner-provider), which callers do not see.

```rust
#[cgp_impl(new ScaledArea<Inner>)]
#[use_provider(Inner: AreaCalculator)]
impl<Inner> AreaCalculator {
    fn area(&self, #[implicit] scale: f64) -> f64 {
        Inner::area(self) * scale * scale
    }
}
```

`Inner` is any provider of the area. A table chooses it, as in
`AreaCalculatorComponent: ScaledArea<RectangleArea>`.

## Forms

The attribute stands below [`#[cgp_impl]`](../components/cgp_impl.md),
[`#[cgp_fn]`](../functions/cgp_fn.md), or [`#[cgp_module]`](../functions/cgp_module.md), where it
holds for all functions of the module. It names a provider, and behind the colon its provider trait.
The attribute adds the bound and leaves the body alone, so write the call as `Inner::area(self)`.

The provider does not have to be a parameter. This function always uses `RectangleArea`, whatever
the type has in its table:

```rust
#[cgp_fn]
#[use_provider(RectangleArea: AreaCalculator)]
pub fn flat_area(&self) -> f64 {
    RectangleArea::area(self)
}
```

- **Several providers** stand in one list, as in
  `#[use_provider(A: AreaCalculator, P: PerimeterCalculator)]`.
- **Several traits of one provider** are joined with a `+`, as in
  `#[use_provider(Inner: AreaCalculator + PerimeterCalculator)]`.
- **Parameters of the trait** follow its name, as in `Inner: Encoder<Message>`. The context is not
  among them, because the macro adds it.
- **Other parts of a bound** are allowed too, as in `Inner: Computer<Code, Input, Output = u32>`,
  `Inner: for<'a> Picker<'a>`, or `Inner: AreaCalculator + 'static`.
- **On a CGP module,** a type of the module has its bare name, as in `ByText: Encoder<Amount>`.

An inner provider can have a default, and a table can then leave it out. Such a struct is [declared
by hand](../components/cgp_impl.md#the-provider).

## Expansion

A provider trait takes the context as its first parameter. The attribute fills it in, and is the
same as this `where` clause:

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

When the trait belongs to the component that the block implements, the
[`IsProviderFor`](../checking/is_provider_for.md) impl asks `Inner` for its marker too. A check then
names what the inner provider lacks. For a component with a lifetime, [an open
bug](../components/cgp_provider.md#errors) limits this.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
UseProviderArgs -> UseProviderArg ( `,` UseProviderArg )* `,`?

UseProviderArg  -> ProviderType `:` ( ProviderBound ( `+` ProviderBound )* `+`? )?

ProviderType    -> Type
ProviderBound   -> TypeParamBound
```

## Errors

**An ordinary trait.** The macro adds the context to every trait, so `#[use_provider(Inner: Clone)]`
fails with `E0107`, as `Clone` takes no parameter. Put such a bound into the `where` clause.

**A comma between two traits of one provider.** In
`#[use_provider(Inner: AreaCalculator, PerimeterCalculator)]`, the macro reads
`PerimeterCalculator` as a second provider, and fails with ``expected `:` ``. Write a `+`.

**A call on `self`.** In `ScaledArea`, `self.area()` asks the context and not `Inner`. With
`#[uses(CanCalculateArea)]` for that call, the table leads back to the same provider:

```text
error[E0275]: [CGP-E020] the wiring for the consumer trait `CanCalculateArea` on context `Room` never resolves, because the lookup leads back to itself
```

Write `Inner::area(self)`.

Source:
[`use_provider/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/use_provider)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
