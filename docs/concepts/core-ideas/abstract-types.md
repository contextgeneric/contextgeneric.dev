---
title: 'Let each context choose a shared type'
sidebar_label: 'Abstract types'
sidebar_position: 5
slug: /concepts/abstract-types
description: 'How generic Rust code can name a number type or an error type that each application picks, without a type parameter on every function that passes it on.'
---

# Abstract types

A shop computes the cost of a carpet with `f64`, and a small device in the same shop uses `f32`.
Generic functions can serve both, with the number type as a parameter:

```rust
use core::ops::Mul;

pub fn floor_area<Scalar>(width: Scalar, depth: Scalar) -> Scalar
where
    Scalar: Copy + Mul<Output = Scalar>,
{
    width * depth
}

pub fn carpet_cost<Scalar>(width: Scalar, depth: Scalar, price: Scalar) -> Scalar
where
    Scalar: Copy + Mul<Output = Scalar>,
{
    floor_area(width, depth) * price
}
```

`carpet_cost` has to repeat the parameter and its bounds, and so does every function that calls it.
A program often has more than one such type. With an error type and a runtime, each signature on the
way has a list such as `<Scalar, E, R>`, even where a function only passes the values on.

The signatures also say more than is true. Each call could choose another number type, although the
shop decides only once. In [Context-Generic Programming (CGP)](/docs/), the type belongs to the
[context](/docs/reference/glossary#context), which makes the choice for all its functions.

## A type that belongs to the context

An abstract type is the associated type of a trait. `#[cgp_type]` declares it, and
[`#[use_type]`](/docs/reference/attributes/use_type) lets a function use it by its name:

```rust
use core::ops::Mul;

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Copy + Mul<Output = Self::Scalar>;
}

#[cgp_fn]
#[use_type(HasScalarType.Scalar)]
pub fn floor_area(&self, #[implicit] width: Scalar, #[implicit] depth: Scalar) -> Scalar {
    width * depth
}

#[cgp_fn]
#[uses(FloorArea)]
#[use_type(HasScalarType.Scalar)]
pub fn carpet_cost(&self, #[implicit] price: Scalar) -> Scalar {
    self.floor_area() * price
}
```

The bounds stand once, on the trait. `Scalar` in the two functions means the type of the context
that they are called on, so the two always agree.

A function that does not use the number does not mention it. This one prints an offer through
another trait, and `Scalar` does not appear in it:

```rust
#[cgp_component(OfferPrinter)]
pub trait CanPrintOffer {
    fn print_offer(&self) -> String;
}

#[cgp_fn]
#[uses(CanPrintOffer)]
pub fn offer_letter(&self, customer: &str) -> String {
    format!("Dear {customer},\n{}", self.print_offer())
}
```

An application can later choose more of its types in this way, and `offer_letter` stays as it is.

## Choosing the type in the wiring {#choosing-the-type-by-wiring}

Each context binds the type in its [wiring](/docs/reference/glossary#wiring), with a `type`
statement:

```rust
#[derive(HasField)]
pub struct Shop {
    pub width: f64,
    pub depth: f64,
    pub price: f64,
}

delegate_components! {
    Shop {
        type scalar_type_provider::Scalar = f64;
    }
}

#[derive(HasField)]
pub struct Device {
    pub width: f32,
    pub depth: f32,
    pub price: f32,
}

delegate_components! {
    Device {
        type scalar_type_provider::Scalar = f32;
    }
}
```

`shop.carpet_cost()` returns an `f64`, and `device.carpet_cost()` an `f32`.

The module `scalar_type_provider` comes from `#[cgp_type]`. The `Scalar` in it is not the type
itself but the name under which a table stores the choice. The [page of the
group](/docs/reference/abstract-types#the-type-and-its-key) in the reference explains when to import
it.

The trait remains an ordinary Rust trait. A context can implement it directly, and code without
CGP's macros can use it in a bound:

```rust
pub struct Calculator;

impl HasScalarType for Calculator {
    type Scalar = f64;
}

pub fn square<Context: HasScalarType>(value: Context::Scalar) -> Context::Scalar {
    value * value
}
```

Like other wiring, a `type` statement is not checked where it stands. With `String` for `Scalar`,
the table compiles, and the missing `Mul` is reported when the type is used or
[checked](./check-traits.md).

## One choice for a whole program

Everything that runs on a context shares its types. The best example is the error type. CGP has a
trait `HasErrorType`, and each function that can fail uses its `Error`. Errors therefore pass from
one function to the next without a conversion, and the application decides in one line what they
are. [Modular error handling](../application-code/modular-error-handling.md) is about this type.

Several applications can share their choices too. Their types get a common path, here `@app.types`,
and one table binds them all:

```rust
#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasUserIdType {
    type UserId;
}

#[cgp_type]
#[prefix(@app.types in DefaultNamespace)]
pub trait HasQuantityType {
    type Quantity;
}

delegate_components! {
    new AppTypes {
        type user_id_type_provider::UserId = String;
        type quantity_type_provider::Quantity = u64;
    }
}

pub struct WebApp;

delegate_components! {
    WebApp {
        namespace DefaultNamespace;

        @app.types: AppTypes,
    }
}
```

A second application adds the same entry. When the shared code gets another type, it is bound once
in `AppTypes`, and the applications do not change. An application cannot replace a single one of
them, since the entry for `@app.types` [covers every type below
it](../sharing-wiring/namespaces.md#overriding-a-bound-entry).
[Namespaces](../sharing-wiring/namespaces.md) explains the paths.

## The type in a field of the context

A context can use its own abstract type in a field. The field then follows the wiring, and nobody
has to change it when the type changes:

```rust
#[derive(HasField)]
pub struct Warehouse {
    pub stock: <Warehouse as HasQuantityType>::Quantity,
    pub name: String,
}

delegate_components! {
    Warehouse {
        namespace DefaultNamespace;

        @app.types: AppTypes,
    }
}
```

To look the type up in the wiring, the compiler has to know something about `Warehouse` first. In
two cases, this depends on the field itself, and the compiler gives up with `E0275`,
`overflow evaluating the requirement`:

- **The type stands alone in the last field.** Whether `Warehouse` has a known size depends on that
  field. Put another one after it, as `name` above.
- **The trait has `Send` as a supertrait,** as `trait HasQuantityType: Send`. Whether `Warehouse` is
  `Send` depends on every field. Put the bound on the type instead, as `type Quantity: Send`.

Writing the concrete type, `stock: u64`, always works. If it differs from the wiring, the methods
that read the field are missing, and the compiler says so.

## What an abstract type does not do

- **It does not hide the type.** Code that knows `Shop` also knows that its `Scalar` is `f64`. Use a
  private field to keep a representation secret.
- **It gives generic code only what its bounds say.** `floor_area` can multiply, because the trait
  asks for `Mul`. A bound on the trait serves all code, and each context has to meet it.
- **It does not make every provider fit.** A provider that is written for `f64` cannot serve
  `Device`.
- **A context has one type for each trait.** A program with two kinds of numbers needs two abstract
  types, or two contexts.

## Where to go next

- [Abstract types](/docs/reference/abstract-types) in the reference says when to declare one, and
  has a page for each construct.
- [CGP modules](../application-code/cgp-modules.md) are for structs that hold abstract types.
- [Implicit arguments](./implicit-arguments.md) let a context supply values in the same way.
- *Comparison:* [ML modules](/docs/comparisons/ml-modules) compares an abstract type with the
  abstract `type t` of a signature.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
