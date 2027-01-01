---
title: '#[derive_dispatch] — enums in a component'
description: 'Let a CGP component take an enum and send it to the provider of its current variant: the #[dispatch] marker, accepted traits, and limits.'
sidebar_label: '#[derive_dispatch]'
sidebar_position: 1
slug: /reference/attributes/derive_dispatch
---

# `#[derive_dispatch]`

`#[derive_dispatch]` lets a component of [Context-Generic Programming (CGP)](/docs/) take an enum
and pass it to the provider for its current variant. It is the attribute behind [enum
dispatch](./index.md) in a wiring table.

```rust
#[cgp_component(AreaCalculator)]
#[derive_dispatch]
pub trait CanCalculateArea<Shape> {
    fn calculate_area(&self, #[dispatch] shape: &Shape) -> f64;
}
```

An application can now wire an enum of shapes to [`UseDispatch`](./use_dispatch.md), as in
`@AreaCalculatorComponent.AnyShape: UseDispatch`. Everything else about the component stays as it
is without the attribute.

## Forms

The attribute stands below [`#[cgp_component]`](../components/cgp_component.md), and takes no
arguments. Each method marks one value with `#[dispatch]`.

### A marked argument

The argument has the type `P`, `&P`, or `&mut P`, where `P` is a type parameter of the trait. It can
stand at any position, and the other arguments pass through unchanged:

```rust
#[cgp_component(ShapeEditor)]
#[derive_dispatch]
pub trait CanEditShape<Shape> {
    fn scale(&self, factor: f64, #[dispatch] shape: &mut Shape);

    fn into_size<Unit: From<f64>>(&self, #[dispatch] shape: Shape) -> Unit;
}
```

### A marked receiver

With the marker on `self`, `&self`, or `&mut self`, the enum is the
[context](/docs/reference/glossary#context). It gets a table of its own, and each payload implements
the trait:

```rust
use cgp::core::component::UseDispatch;

#[cgp_component(PerimeterCalculator)]
#[derive_dispatch]
pub trait HasPerimeter {
    fn perimeter(#[dispatch] &self) -> f64;
}

impl HasPerimeter for Circle {
    fn perimeter(&self) -> f64 {
        2.0 * core::f64::consts::PI * self.radius
    }
}

delegate_components! {
    AnyShape {
        PerimeterCalculatorComponent: UseDispatch,
    }
}
```

All methods of a trait mark the same type: the receiver in each, or arguments of one parameter.

### The rest of the trait

- **Methods** can have further arguments, generic parameters, a default body, and `async`. A trait
  needs at least one method, and each one needs a marker.
- **An associated type,** as `type Reply;`, has to be the same for every variant. Declared as
  `type Reply: ?Sized;`, it can be `str`.
- **Types from [`#[use_type]`](../abstract-types/use_type.md),** such as `Error`, work as usual.
  With a marked receiver, each payload needs the same type as the enum. Import such a type in place
  of writing `Self::Error`. An imported type without a known size, such as a `Name` that is `str`,
  then works as `&Name`, and not in a `Box<Name>`.
- **Bounds on the marked parameter,** as in `CanSummarize<T: Debug>`, hold for each payload. With
  `T: ?Sized`, the component also serves a type such as `str`.
- **The marked type stands nowhere else** in a method, as in `-> Shape` or `other: &Shape`. The
  variants have different types there, and one signature could not serve them all.
- **An associated const** is refused, since nothing makes the variants agree on its value.

`#[cgp_getter]` and `#[cgp_type]` do not take the attribute.

## Expansion

The component gets a provider impl for `UseDispatch`, and a hidden trait for each method that goes
through the variants. This is the impl for the area:

```rust
impl<__Context__, Shape, __Inner__> AreaCalculator<__Context__, Shape>
for UseDispatch<__Inner__>
where
    Shape: HasFields + HasExtractorRef,
    for<'__a__> <Shape as HasFields>::Fields: __CgpDispatchWalk__AreaCalculator__calculate_area<
        '__a__,
        __Context__,
        __Inner__,
        <Shape as HasExtractorRef>::ExtractorRef<'__a__>,
    >,
{
    fn calculate_area(__arg_0__: &__Context__, __arg_1__: &Shape) -> f64 {
        <<Shape as HasFields>::Fields as __CgpDispatchWalk__AreaCalculator__calculate_area<
            '_,
            __Context__,
            __Inner__,
            _,
        >>::dispatch(__arg_0__, HasExtractorRef::extractor_ref(__arg_1__))
    }
}
```

`Shape::Fields` is the list of the enum's variants. The hidden trait has one impl for a list with a
first variant. It tries that variant, calls the provider of its payload on a match, and otherwise
goes on with the rest of the list:

```rust
fn dispatch(__arg_0__: &__Context__, __arg_1__: __Extractor__) -> f64 {
    match ExtractField::extract_field(
        __arg_1__,
        ::core::marker::PhantomData::<__Tag__>,
    ) {
        ::core::result::Result::Ok(__value__) => {
            <__Inner__ as AreaCalculator<
                __Context__,
                __Value__,
            >>::calculate_area(__arg_0__, __value__)
        }
        ::core::result::Result::Err(__remainder__) => {
            <__Rest__ as __CgpDispatchWalk__AreaCalculator__calculate_area<
                '__a__,
                __Context__,
                __Inner__,
                <__Extractor__ as ExtractField<__Tag__>>::Remainder,
            >>::dispatch(__arg_0__, __remainder__)
        }
    }
}
```

The impl for the empty list is reached by no value, and compiles only when every variant was tried.
A missing variant can therefore not slip through. The names with `__CgpDispatchWalk__` appear in
errors, where you can read past them to the payload.

## Errors

**A payload without a provider.** When `App` has no entry for `Rectangle`, a check of `AnyShape`
fails. Rust gives two errors, and the second one names the payload, as
`` `UseContext: AreaCalculator<App, Rectangle>` ``. [`cargo cgp
check`](/docs/tooling/cargo-cgp/check) leads with the missing entry:

```text
error[E0277]: [CGP-E001] missing wiring for `@AreaCalculatorComponent.Rectangle` on `App`
```

**An enum that borrows.** Here `Token<'a>` holds a `&'a str`, and the method takes `&T`:

```rust
fn show(text: &str) -> String {
    App.print(&Token::Word(Word(text)))
}
```

```text
error[E0521]: borrowed data escapes outside of function
```

The note below it says that "this implies a `'static` lifetime". The impl of `UseDispatch` asks for
a borrowed view of the enum for every lifetime, and Rust proves that only for an enum that outlives
them all. Pass the enum by value, as `#[dispatch] value: T`, or declare the lifetime of the borrow
on the trait.

**A provider for `UseDispatch` by hand** overlaps the generated one and fails with `E0119`, also for
a type such as `String`. Write a provider of your own, and wire the type to it.

**Return types that the macro cannot see through.** Rust reports these on generated code:

| You write | The error | Write |
| --- | --- | --- |
| `-> Cow<str>` | `E0106`, `missing lifetime specifier` | `Cow<'_, str>` |
| `-> impl Iterator<Item = u8>` | `E0308`, `` `match` arms have incompatible types `` | `Box<dyn Iterator<Item = u8>>` |
| `type Out<'a>` or `type Out<X>` in the trait | `E0107` | A type without parameters |

**Open bugs.** Each of these compiles without the attribute:

- An `async fn` cannot return a borrow of an abstract type, as `&Text` for an imported `Text`
  (`E0309`). Return an owned value.
- A returned `impl Future<Output = T> + Send` fails with `E0277`. Leave `+ Send` out. The future is
  `Send` on a concrete context when that of each variant is, unless the method returns a borrow of
  the marked value.
- A bound on a lifetime in the parameter list, as `fn pick<'a: 'b, 'b>`, is lost. Write it in a
  `where` clause.
- Without a receiver, an output needs its lifetime written out, as
  `fn encode<'a>(#[dispatch] value: &'a T) -> &'a str`.

Two limits come from the types. An enum that contains itself, through a `Box`, overflows (`E0275`)
with a provider that is generic over the context; write the provider of the box for the concrete
context. An enum without variants gets no impl of a trait with an associated type.

Source:
[`derive_dispatch/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/attributes/derive_dispatch)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
