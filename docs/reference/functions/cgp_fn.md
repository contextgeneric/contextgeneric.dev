---
title: '#[cgp_fn] — a method from a function'
description: 'Turn a Rust function into a trait with one implementation, for every CGP context with the fields it reads: names, generics, attributes, expansion.'
sidebar_label: '#[cgp_fn]'
sidebar_position: 1
slug: /reference/macros/cgp_fn
---

# `#[cgp_fn]`

`#[cgp_fn]` turns a function into a method of every type that has what the function needs. It is the
first [construct without wiring](./index.md) to try in [Context-Generic Programming (CGP)](/docs/).

```rust
use cgp::prelude::*;

#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}
```

`rectangle.rectangle_area()` now works on `Rectangle`, and on every other struct with these two
fields.

## Forms

The attribute stands on a free function. The name of the function becomes the name of the method.
The trait gets the same name in PascalCase, here `RectangleArea`. Name the trait yourself with an
argument:

```rust
#[cgp_fn(CanCalculateArea)]
pub fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}
```

Do this also when the name would be taken. `fn send`, `fn clone`, and `fn drop` give traits that
hide those of Rust in the module. A type of the same name fails with `E0428`, and a parameter of the
same name, as in `fn scalar<Scalar>`, with `E0404`.

### The parts of the function

- **Visibility:** the trait has that of the function.
- **Receiver:** `&self`, `&mut self`, `self`, or another form of `self`. Without one, the function
  is called on the type, as `App::function()`. It can use the types and traits of the context then,
  and not its fields.
- **Arguments:** those with [`#[implicit]`](../fields/implicit.md) are read from the context, and
  leave the signature. The others stay, and can have a pattern.
- **`async` and `unsafe`** are kept. Put [`#[async_trait]`](../components/async_trait.md) below
  `#[cgp_fn]` on an `async fn`, which turns off a lint of Rust. A `const fn` fails with `E0379`.

### Generics and bounds

The place of a parameter or a bound decides who sees it:

| You write | It stands on |
| --- | --- |
| A parameter with its bounds, as `<T: Display>` | The trait and the impl |
| A `where` clause | The impl alone |
| [`#[extend_where(..)]`](../dependencies/extend_where.md) | The trait and the impl |
| [`#[impl_generics(..)]`](../dependencies/impl_generics.md) | The impl alone |

This function gives a trait `Square<Scalar>`, whose callers do not see that the body multiplies:

```rust
#[cgp_fn]
pub fn square<Scalar>(&self, #[implicit] side: Scalar) -> Scalar
where
    Scalar: Mul<Output = Scalar> + Copy,
{
    side * side
}
```

Generic code that uses the trait has to repeat the parameter. For a type that only the body needs,
`#[impl_generics]` avoids this. For a type that several functions agree on, use an [abstract
type](../abstract-types/index.md).

The parameter belongs to the trait, so one call cannot choose it, as [below](#errors). For a type
that each call chooses, take the argument as `impl Trait`:

```rust
#[cgp_fn]
pub fn label(&self, #[implicit] name: &str, value: impl Display) -> String {
    format!("{name}: {value}")
}
```

A named lifetime is a parameter of the trait as well. Code that calls `fn pick<'a>(..)` asks for it
as `#[uses(for<'a> Pick<'a>)]`.

A function of a [CGP module](./cgp_module.md) keeps its parameters on the method.

### Companion attributes

These attributes stand below `#[cgp_fn]`, in any order:

| Attribute | What it adds |
| --- | --- |
| [`#[uses(..)]`](../dependencies/uses.md) | A trait that the body calls on `self` |
| [`#[use_type(..)]`](../abstract-types/use_type.md) | An abstract type by its bare name |
| [`#[extend(..)]`](../dependencies/extend.md) | A supertrait, which callers can use too |
| [`#[use_provider(..)]`](../dependencies/use_provider.md) | An inner provider that the body calls |
| [`#[handle_error]`](../error-handling/handle_error.md) | The error type of the context, and short calls to raise errors |
| [`#[handle_log]`](../logging/handle_log.md) | The macros such as `log_info!` |
| [`#[builder(..)]`](../extensible-data/builder-functions/builder.md) | A step that puts the result into a field of a context under construction |

The last three can stand once. The others take a list, and can be repeated.

A doc comment goes to the method. Every other attribute, such as `#[allow(..)]`, goes to the trait
and the impl.

## Expansion {#under-the-hood}

The macro writes the trait and one impl. The `scaled_rectangle_area` of the
[overview](./index.md#example) becomes this:

```rust
pub trait ScaledRectangleArea {
    fn scaled_rectangle_area(&self) -> f64;
}

impl<__Context__> ScaledRectangleArea for __Context__
where
    Self: RectangleArea,
    CopyField: ValueGetter<Self, Symbol!("scale_factor"), Value = f64>,
{
    fn scaled_rectangle_area(&self) -> f64 {
        let scale_factor: f64 =
            <CopyField as ValueGetter<Self, Symbol!("scale_factor")>>::get_value(
                self,
                PhantomData,
            );

        self.rectangle_area() * scale_factor * scale_factor
    }
}
```

`__Context__` is the type that the method is called on. The implicit argument has become a bound and
a `let`. `CopyField` reads the field and copies it, because `f64` is an owned type.

The bounds of the impl stand in this order, which helps to read a longer expansion:

1. the `where` clause of the function
2. the traits of `#[extend]`, and then those of `#[uses]`
3. the predicates of `#[extend_where]`
4. the needs of `#[handle_error]`, and then those of `#[handle_log]`
5. the fields of the implicit arguments
6. the traits of `#[use_type]`, and then those of `#[use_provider]`

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
CgpFnArgs -> IDENTIFIER?
```

A function whose name has no PascalCase form, such as `_2d`, needs the argument.

## Errors

**A type argument at the call.** With `fn show<Value: Display>(&self, value: Value)`, the call
`App.show::<u8>(1)` fails with `E0107`, `method takes 0 generic arguments`. The parameter belongs to
the trait `Show<Value>`. Leave the argument out, or write `Show::<u8>::show(&App, 1)`.

**Attributes that belong to the method.** This is an open bug. The macro puts `#[inline]` and
`#[track_caller]` on the trait, where Rust rejects them with
``the `inline` attribute cannot be used on traits``. `#[must_use]` and `#[cold]` have no effect and
give a warning, and `#[deprecated]` also warns at the generated impl. Put such an attribute on a
plain function that the body calls, or on a function of a [CGP module](./cgp_module.md).

Source:
[`cgp_fn/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_fn)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
