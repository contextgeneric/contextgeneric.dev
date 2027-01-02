---
title: '#[derive_delegate] — dispatch in older code'
description: 'The older CGP attribute that lets UseDelegate choose the provider for each type parameter of a trait: its keys, wrappers of your own, and its expansion.'
sidebar_label: '#[derive_delegate]'
sidebar_position: 12
slug: /reference/attributes/derive_delegate
---

# `#[derive_delegate]`

`#[derive_delegate]` lets a table choose the provider of a
[component](../components/cgp_component.md) by a type parameter, through
[`UseDelegate`](./use_delegate.md). It is the older form of this in [Context-Generic Programming
(CGP)](/docs/). New code uses
[`open`](./delegate_components.md#choosing-a-provider-per-type-the-open-statement) in the
[table](./index.md), which needs no attribute.

```rust
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
#[derive_delegate(UseDelegate<Shape>)]
pub trait CanCalculateArea<Shape> {
    fn area(&self, shape: &Shape) -> f64;
}
```

The entry of a context then names a table with the shapes as its keys, as on the page of
[`UseDelegate`](./use_delegate.md).

## Forms

The argument is a wrapper, with the parameter of the trait that is the key:

| Argument | Entry of the inner table |
| --- | --- |
| `UseDelegate<Shape>` | `Rectangle: RectangleArea` |
| `UseDelegate<(Code, Input)>` | `(Area, Rectangle): RectangleArea` |
| `UseDelegate<(Shape,)>` | `(Rectangle,): RectangleArea` |

A key is a type parameter of the trait, and not a lifetime or a type such as `Vec<Shape>`.

The wrapper can also be a struct of your own with one parameter. A trait with two parameters can
then choose by either of them, with one attribute for each:

```rust
pub struct UseInputTable<Components>(pub PhantomData<Components>);

#[cgp_component(Computer)]
#[derive_delegate(UseDelegate<Code>)]
#[derive_delegate(UseInputTable<Input>)]
pub trait CanCompute<Code, Input> {
    type Output;

    fn compute(&self, code: PhantomData<Code>, input: Input) -> Self::Output;
}
```

The wrapper is a single word, so import it. Two attributes with the same wrapper conflict (`E0119`).

## Expansion

The attribute adds an impl for the wrapper. With readable names, the one of `CanCalculateArea` is:

```rust
impl<Context, Shape, Components, Delegate> AreaCalculator<Context, Shape>
    for UseDelegate<Components>
where
    Components: DelegateComponent<(Shape), Delegate = Delegate>,
    Delegate: AreaCalculator<Context, Shape>,
{
    fn area(context: &Context, shape: &Shape) -> f64 {
        <Delegate as AreaCalculator<Context, Shape>>::area(context, shape)
    }
}
```

`(Shape)` is the type `Shape` in parentheses, and not a tuple. An impl of
[`IsProviderFor`](../checking/is_provider_for.md) stands beside this one, so that an error names
what the provider in the inner table lacks.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html):

```text
DeriveDelegateArgs -> Wrapper `<` KeyParams `>`

Wrapper            -> IDENTIFIER

KeyParams          -> IDENTIFIER
                    | `(` IDENTIFIER ( `,` IDENTIFIER )* `,`? `)`
```

## Errors

**A key that is no parameter of the trait** fails with ``cannot find type `Shape` in this scope``
(`E0425`). If a type of that name is in scope, as in `UseDelegate<String>`, the attribute compiles.
Every lookup then uses `String` as its key.

**Both forms in one table** conflict, since `open AreaCalculatorComponent;` is an entry for the
component as well (`E0119`). Use one of them for each component.

Source:
[`derive_delegate/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/derive_delegate)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
