---
title: 'Convert and handle enums that share variants'
sidebar_label: 'Extensible variants'
sidebar_position: 2
slug: /concepts/extensible-variants
description: 'How code can work with the variants of a Rust enum that it does not name: conversions between enums, one handler for several, and a check that none is left out.'
---

# Extensible variants

A library for sensors has an enum of readings. An application needs the same readings and one more,
so it has an enum of its own:

```rust
#[derive(Debug, PartialEq, CgpData)]
pub enum Reading {
    Temperature(u64),
    Label(String),
}

#[derive(Debug, PartialEq, CgpData)]
pub enum ExtendedReading {
    Temperature(u64),
    Label(String),
    Flag(bool),
}

pub fn extend_by_hand(reading: Reading) -> ExtendedReading {
    match reading {
        Reading::Temperature(value) => ExtendedReading::Temperature(value),
        Reading::Label(text) => ExtendedReading::Label(text),
    }
}
```

Each arm of this `match` repeats a name that both enums have already. A function that prints a
reading also needs a `match` for each of the two.

With [Context-Generic Programming (CGP)](/docs/), code can work with the variants of an enum without
naming the enum. The names and the types of the payloads are enough. Such enums are called
**extensible variants**. The enums themselves stay ordinary Rust enums, and nobody can add a variant
to one from outside.

## Converting between enums

[`#[derive(CgpData)]`](/docs/reference/derives/derive_cgp_data) on both enums makes the conversion
available:

```rust
use cgp::core::field::impls::{CanDowncast, CanUpcast};

pub fn extend(reading: Reading) -> ExtendedReading {
    reading.upcast(PhantomData::<ExtendedReading>)
}

pub fn narrow(reading: ExtendedReading) -> Option<Reading> {
    reading.downcast(PhantomData::<Reading>).ok()
}
```

`upcast` always succeeds, because the larger enum has every variant of the smaller one. The compiler
checks this, with the types of the payloads. `downcast` can fail. For a `Flag`, it returns an `Err`
with the value, which another conversion can try.

## An enum as a list of variants

The derive describes the enum as a list with the name and the payload of each variant. For
`Reading`, it is this type:

```rust
Sum![Field<Symbol!("Temperature"), u64>, Field<Symbol!("Label"), String>]
```

A `Sum!` stands for one of its items, where the [`Product!` of a
struct](./extensible-records.md#a-struct-as-a-list-of-fields) stands for all of them. The list is
the **shape** of the enum, and [`Enum!`](/docs/reference/macros/enum) writes it in the form of the
enum itself, as `Enum! { Temperature(u64), Label(String) }`.

## Taking an enum apart

Generic code cannot use a `match`, since it does not know the variants. It tries one name after
another:

```rust
use cgp::core::field::traits::{ExtractField, FinalizeExtract, HasExtractor};

pub fn describe(reading: Reading) -> String {
    let rest = match reading
        .to_extractor()
        .extract_field(PhantomData::<Symbol!("Temperature")>)
    {
        Ok(celsius) => return format!("{celsius} °C"),
        Err(rest) => rest,
    };

    match rest.extract_field(PhantomData::<Symbol!("Label")>) {
        Ok(text) => text,
        Err(rest) => rest.finalize_extract(),
    }
}
```

`extract_field` returns the payload if the value has the variant. Otherwise, it returns the rest,
whose type no longer has this variant. After both names, the rest is a type without any variant. No
value of it can exist, and `finalize_extract` is defined only for such a type.

This replaces the check that a `match` has. If `describe` left out the `Label`, the last line would
not compile. There is no `_` arm and no `unreachable!()`.

You rarely write such a chain yourself. It shows what `downcast` and the next section do.

## One handler for several enums

Every payload of the two enums can be displayed. A component with
[`#[derive_dispatch]`](/docs/reference/attributes/derive_dispatch) takes the enum apart, and hands
the payload to a [provider](/docs/reference/glossary#provider):

```rust
use core::fmt::Display;

use cgp::core::component::UseDispatch;

#[cgp_component(Shower)]
#[derive_dispatch]
pub trait CanShow<Value> {
    fn show(&self, #[dispatch] value: &Value) -> String;
}

#[cgp_impl(new ShowWithDisplay)]
impl<Value: Display> Shower<Value> {
    fn show(&self, value: &Value) -> String {
        value.to_string()
    }
}

pub struct App;

delegate_components! {
    App {
        open ShowerComponent;

        @ShowerComponent.[Reading, ExtendedReading]: UseDispatch<ShowWithDisplay>,
    }
}
```

`App.show(&reading)` works for both enums. Neither the provider nor the table names a variant. An
enum with a payload that cannot be displayed is refused when it is added to the table and
[checked](../core-ideas/check-traits.md).

Often, each payload needs code of its own. The table then has an entry for each type, and
`UseDispatch` chooses among them, as [Dispatching on enum
variants](../choosing-implementations/dispatching.md) shows.

## The limits

- **A variant holds one value without a name, or nothing.** Put the fields of
  `Circle { radius: u64 }` into a struct, and write `Circle(Circle)`.
- **Variants without a payload look alike.** Each of them has the payload `Nil`, so code that gets
  only the payload cannot tell two of them apart. The name can, with a [dispatch
  combinator](/docs/reference/handlers/dispatch).
- **Names and types have to match.** A `Label(String)` does not become a `Label(&'static str)`.
- **The enum needs the derive.** An enum of another crate without it can be converted only by a
  `match`.

For one enum with one function, a `match` is the better choice.

## Where to go next

- [Dispatching on enum variants](../choosing-implementations/dispatching.md) is about the choice of
  code for each variant.
- [Extensible data](/docs/reference/extensible-data) in the reference has every derive, conversion,
  and trait.
- *In practice:* the [expression interpreter](/docs/projects/cgp-examples/expression) adds operators
  to a language without an edit of the code for the others.
- *Comparison:* [Row polymorphism](/docs/comparisons/row-polymorphism) sets these enums beside the
  variants of functional languages.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
