---
title: 'Build a struct from parts, checked at compile time'
sidebar_label: 'Extensible records'
sidebar_position: 1
slug: /concepts/extensible-records
description: 'How a Rust struct can give other code the names and types of its fields, so that one struct fills another, and how the compiler finds a field that is missing.'
---

# Extensible records

An application reads its settings from two files, and each file has a struct of its own. In the end,
one `App` needs the fields of both:

```rust
#[derive(CgpData)]
pub struct DatabaseConfig {
    pub database: String,
}

#[derive(CgpData)]
pub struct HttpConfig {
    pub http_timeout: u32,
    pub feature_flag: bool,
}

#[derive(CgpData)]
pub struct App {
    pub database: String,
    pub http_timeout: u32,
    pub feature_flag: bool,
}

pub fn copy_by_hand(database: DatabaseConfig, http: HttpConfig) -> App {
    App {
        database: database.database,
        http_timeout: http.http_timeout,
        feature_flag: http.feature_flag,
    }
}
```

`copy_by_hand` names every field, although the structs agree on the names already. A new field in
`HttpConfig` needs a new line here. The function also works for one target alone. Another
application with some of these fields needs another function.

[Context-Generic Programming (CGP)](/docs/) lets code work with the fields of a struct without
naming the struct. Such structs are called **extensible records**, after a feature of some
functional languages.

## Filling one struct from others

The attribute [`#[derive(CgpData)]`](/docs/reference/derives/derive_cgp_data) above makes the fields
available. The copy then needs no field names:

```rust
use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::{FinalizeBuild, HasBuilder};

pub fn merge(database: DatabaseConfig, http: HttpConfig) -> App {
    App::builder()
        .build_from(database)
        .build_from(http)
        .finalize_build()
}
```

`builder()` starts an `App` without any field. Each `build_from` moves all fields of its argument
into the fields with the same name and type. `finalize_build` returns the finished `App`.

A mistake does not compile. Without the line for `http`, there is no `finalize_build()` to call, and
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the missing fields:

```text
error[E0599]: [CGP-E050] fields `http_timeout` and `feature_flag` of `App` are not set
```

It is also an error when `HttpConfig` has a field that `App` lacks. No value is dropped silently.

## A struct as a list of fields

The derive describes the struct as a type. For `HttpConfig`, this type is a list with the name and
the type of each field:

```rust
Product![Field<Symbol!("http_timeout"), u32>, Field<Symbol!("feature_flag"), bool>]
```

The names are types as well, written with [`Symbol!`](/docs/reference/macros/symbol), so the
compiler can compare them. This list is the **shape** of the struct. Code that needs to write one
uses [`Struct!`](/docs/reference/macros/struct), which looks like the struct itself:

```rust
Struct! { http_timeout: u32, feature_flag: bool }
```

A struct with unnamed fields, such as `Point(f64, f64)`, has a list too. Its names are the
positions, `Index<0>` and `Index<1>`. This also holds for a struct with a single field, such as
`Meters(f64)`, whose shape is a list of one.

Generic code goes through such a list from the first field to the last. `build_from` does this, and
so does code that writes any struct as JSON. Code that needs one field asks for this field alone, as
an [implicit argument](../core-ideas/implicit-arguments.md) does.

## Partial records

Between `builder()` and `finalize_build()`, the value is neither an `App` nor a list. It is a
**partial record**: a struct that the derive adds, with the same fields, and with a parameter for
each. The parameter says whether the field is set.

Setting a field returns a value of another type. This is how the compiler knows at each point which
fields are there. `finalize_build` is defined only for the type with all of them, and no field can
be set twice.

The fields can be read before the record is complete, one by one. A step can therefore use what an
earlier step has set. [Application builders](../application-code/application-builders.md) uses this
to build an application from one function for each field.

## The limits

- **Names and types have to match exactly.** A `timeout` of one struct does not fill an
  `http_timeout`. Two fields that are both `timeout: u32` match, also when one means seconds and the
  other milliseconds.
- **Every field has to be set,** also one of the type `Option<T>`. The [optional
  fields](/docs/reference/extensible-data/optional-fields) of CGP allow a field to stay empty, or to
  get a default.
- **The struct needs the derive.** For a struct of another crate without it, write the copy by hand.

For two structs that are merged at one place, the function at the top of the page is shorter and
just as safe.

## Where to go next

- [Extensible variants](./extensible-variants.md) does the same for the variants of an enum.
- [Application builders](../application-code/application-builders.md) is the most common use of
  partial records.
- [Extensible data](/docs/reference/extensible-data) in the reference has every derive and trait.
- *Comparison:* [Row polymorphism](/docs/comparisons/row-polymorphism) sets these records beside
  those of functional languages.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
