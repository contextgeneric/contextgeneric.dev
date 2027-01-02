---
title: '#[extend_where] — a condition on the trait'
description: 'Put a where clause on the trait that #[cgp_fn] or #[cgp_module] generates, so that a type that breaks it fails where the CGP trait is named.'
sidebar_label: '#[extend_where]'
sidebar_position: 4
slug: /reference/attributes/extend_where
---

# `#[extend_where]`

`#[extend_where(..)]` puts a `where` clause on the trait that
[`#[cgp_fn]`](../functions/cgp_fn.md) generates in [Context-Generic Programming (CGP)](/docs/). The
`where` clause of the function itself stands on the impl, where [callers do not see
it](./index.md#needs-and-promises).

```rust
use core::ops::Mul;

use cgp::prelude::*;

#[cgp_fn]
#[extend_where(Scalar: Clone)]
pub fn rectangle_area<Scalar>(
    &self,
    #[implicit] width: &Scalar,
    #[implicit] height: &Scalar,
) -> Scalar
where
    Scalar: Mul<Output = Scalar>,
{
    width.clone() * height.clone()
}
```

`RectangleArea<Scalar>` can now be named only for a `Scalar` with `Clone`. For a type `NoClone`,
this function fails at its bound:

```rust
fn print_area<T: RectangleArea<NoClone>>(shape: &T) { /* ... */ }
```

```text
error[E0277]: the trait bound `NoClone: Clone` is not satisfied
```

With `Scalar: Clone` in the `where` clause of the function, Rust accepts `print_area`. The error
then comes later, where somebody calls it.

## Forms

The attribute takes a list of predicates, as in any `where` clause:

```rust
#[extend_where(Values: 'static, for<'a> &'a Values: IntoIterator)]
```

It also stands below [`#[cgp_module]`](../functions/cgp_module.md), where it holds for the trait of
the module. A [component](../components/cgp_component.md) does not need it, because the `where`
clause of its trait is part of the trait already.

**Callers have to state the condition too.** Generic code that names the trait repeats it:

```rust
fn area_of<T, Scalar>(shape: &T) -> Scalar
where
    T: RectangleArea<Scalar>,
    Scalar: Clone,
{
    shape.rectangle_area()
}
```

Without `Scalar: Clone`, `area_of` fails with `E0277`. Only a bound on `Self` is passed on to
callers, and [`#[extend]`](./extend.md) is the shorter form for it.

## Expansion

The predicate stands on the trait and on the impl. The `where` clause of the function stands on the
impl alone:

```rust
pub trait RectangleArea<Scalar>
where
    Scalar: Clone,
{
    fn rectangle_area(&self) -> Scalar;
}

impl<__Context__, Scalar> RectangleArea<Scalar> for __Context__
where
    Scalar: Mul<Output = Scalar>,
    Scalar: Clone,
    Self: HasField<Symbol!("width"), Value = Scalar>
        + HasField<Symbol!("height"), Value = Scalar>,
{
    fn rectangle_area(&self) -> Scalar { /* reads the fields, then runs the body */ }
}
```

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
ExtendWhereArgs -> ( WherePredicate ( `,` WherePredicate )* `,`? )?
```

Source:
[`function.rs`](https://github.com/contextgeneric/cgp/blob/main/crates/macros/cgp-macro-core/src/types/attributes/function.rs)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
