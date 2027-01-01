---
title: '#[uses] — ask for a trait'
description: 'Name the traits that a CGP function or provider calls on its context. The bounds stand on the impl, so callers of the trait do not see them.'
sidebar_label: '#[uses]'
sidebar_position: 1
slug: /reference/attributes/uses
---

# `#[uses]`

`#[uses(..)]` names the traits that a function or a provider of [Context-Generic Programming
(CGP)](/docs/) calls on `self`. It states a [need](./index.md#needs-and-promises), which callers do
not see.

```rust
#[cgp_fn]
#[uses(CanCalculateArea)]
pub fn carpet_cost(&self, #[implicit] price: f64) -> f64 {
    self.area() * price
}
```

Every type that can calculate its area and has a `price` gets `carpet_cost`, whichever
[provider](/docs/reference/glossary#provider) it uses for the area.

## Forms

The attribute stands below [`#[cgp_fn]`](../functions/cgp_fn.md),
[`#[cgp_impl]`](../components/cgp_impl.md), or [`#[cgp_module]`](../functions/cgp_module.md), where
it holds for all functions of the module. It takes a list:

```rust
#[uses(CanCalculateArea, CanCompute<Code, Input>, Display)]
```

- **A trait** can come from `#[cgp_fn]`, from a component, or from Rust. Write it with its
  parameters, as in a bound.
- **Every other bound on `Self`** works as well, such as `'static` or
  `for<'a> PartialEq<&'a str>`. Rust refuses `?Sized` here.
- **The type of a trait** can be fixed, as in `Iterator<Item = u8>`. For an [abstract
  type](/docs/reference/glossary#abstract-type), prefer
  `#[use_type(HasErrorType.{Error = AppError})]`, which also [brings in the bare name
  `Error`](../abstract-types/use_type.md).

`#[uses]` does not bring in the types of a trait. To name the `Foo` of a trait in a signature, add
`#[use_type(HasFooType.Foo)]`.

## Expansion

The attribute is a `where` clause on `Self`, and the trait does not change:

```rust
pub trait CarpetCost {
    fn carpet_cost(&self) -> f64;
}

impl<__Context__> CarpetCost for __Context__
where
    Self: CanCalculateArea,
    CopyField: ValueGetter<Self, Symbol!("price"), Value = f64>,
{
    fn carpet_cost(&self) -> f64 { /* reads `price`, then runs the body */ }
}
```

In a provider, the bound names the context. It also stands on the
[`IsProviderFor`](../checking/is_provider_for.md) impl, so a
[check](../checking/check_components.md) names the trait that a type lacks.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
UsesArgs -> ( TypeParamBound ( `,` TypeParamBound )* `,`? )?
```

## Errors

**The provider trait in place of the consumer trait.** `#[uses(AreaCalculator)]` fails with
`E0107`, ``missing generics for trait `AreaCalculator` ``. The provider trait takes the context as a
parameter. Name the trait with the method that you call, here `CanCalculateArea`.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) says so:

```text
error[E0107]: [CGP-E037] `AreaCalculator` is a provider trait and cannot be a `#[uses]` dependency; a dependency names its consumer trait `CanCalculateArea`
```

If you mean one certain provider, use [`#[use_provider]`](./use_provider.md).

Source:
[`uses.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/attributes/uses.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
