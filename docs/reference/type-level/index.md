---
title: 'Type-level names and lists in Rust errors'
description: 'How to read Symbol, Chars, Cons, Either, and PathCons in a Rust error: names and lists that CGP writes as types, and the macros that write them.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Type-level names and lists

[Context-Generic Programming (CGP)](/docs/) finds a field by its name while the program is compiled.
For this, names and lists of fields have to be types. Your code has them in a short form, such as
`Symbol!("width")`. rustc prints the long form, which this page helps you to read.

## Example

This `Rectangle` lacks the field `width`:

```rust
use cgp::prelude::*;

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleArea)]
impl AreaCalculator {
    fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
        width * height
    }
}

#[derive(HasField)]
pub struct Rectangle {
    pub height: f64,
}

delegate_and_check_components! {
    Rectangle {
        AreaCalculatorComponent: RectangleArea,
    }
}
```

rustc prints the name as a list of its characters. Without the paths, its message reads:

```text
help: the trait `HasField<Symbol<5, Chars<'w', Chars<'i', Chars<'d', Chars<'t', Chars<_, Nil>>>>>>>` is not implemented for `Rectangle`
      but trait `HasField<Symbol<6, Chars<'h', Chars<'e', Chars<'i', Chars<'g', Chars<_, Chars<'t', Nil>>>>>>>>` is implemented for it
```

Read the characters in turn: `width` is missing, and `height` is there. An `_` stands for a
character that both names have at the same place, here the `h`.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) prints the name itself:

```text
error[E0277]: [CGP-E001] missing field `width` on `Rectangle`
```

## The long forms

Each short form has one long form:

| In your code | In an error |
| --- | --- |
| `Symbol!("abc")` | `Symbol<3, Chars<'a', Chars<'b', Chars<'c', Nil>>>>` |
| `Product![A, B]` | `Cons<A, Cons<B, Nil>>` |
| `Sum![A, B]` | `Either<A, Either<B, Void>>` |
| `Path!(@app.Foo)` | `PathCons<Symbol<3, Chars<'a', ..>>, PathCons<Foo, Nil>>` |

Every list is a first entry and the rest, and its last cell is `Nil` or `Void`. These types also
appear alone:

- **`Index<0>`** is the first field of a tuple struct, which has no name.
- **`Field<Tag, Value>`** is a value with its name, as in the list of a struct's fields.
- **`Life<'a>`** is a lifetime in the place of a type.

## Lists that generic code walks

Generic code cannot go through the fields of a struct that it does not know. With a list as a type,
it can. An impl for `Nil` ends the walk, and one for `Cons` takes the first entry and goes on with
the rest. This trait collects the names of all fields:

```rust
use cgp::core::field::traits::{HasFields, StaticString};
use cgp::core::field::types::{Cons, Field, Nil};
use cgp::prelude::*;

pub trait FieldNames {
    fn field_names() -> Vec<&'static str>;
}

impl FieldNames for Nil {
    fn field_names() -> Vec<&'static str> {
        Vec::new()
    }
}

impl<Tag, Value, Rest> FieldNames for Cons<Field<Tag, Value>, Rest>
where
    Tag: StaticString,
    Rest: FieldNames,
{
    fn field_names() -> Vec<&'static str> {
        let mut names = vec![Tag::VALUE];
        names.extend(Rest::field_names());
        names
    }
}

#[derive(HasFields)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub fn person_field_names() -> Vec<&'static str> {
    <Person as HasFields>::Fields::field_names()
}
```

`person_field_names()` returns `["name", "age"]`. The derive writes the list `Fields` for `Person`.
For a tuple struct, this trait fails with `E0599`, since such fields have an
[`Index`](./index_type.md) in place of a name. [Extensible
records](/docs/concepts/extensible-records) explains what such a list makes possible.

## When to use it

Most programs write only a few of these types, and the macros write the others:

| You want to | Write |
| --- | --- |
| Name a field in a table or a bound | [`Symbol!`](./symbol.md), or [`Index`](./index_type.md) for a tuple struct |
| Pass the steps of a pipeline | [`Product!`](./product.md) |
| Name all fields of a struct, or all variants of an enum | [`Struct!`](../extensible-data/shapes/struct.md) or [`Enum!`](../extensible-data/shapes/enum.md) |
| Walk a list in generic code | Impls for [`Cons`](./cons.md) and [`Nil`](./nil.md), or for [`Either`](./either.md) and [`Void`](./void.md) |
| Get the text of a name | [`StaticString`](./static_string.md) |
| Check a component with a lifetime | [`Life`](./life.md) |

To read a field of a context, use an [`#[implicit]`](../fields/implicit.md) argument. It writes the
name as a type for you.

## Rules for the group

- **Imports:** `Symbol!`, `Product!`, `product!`, `Sum!`, and `PhantomData` are in the prelude. The
  types behind them come from `cgp::core::field::types`, `StaticString` from
  `cgp::core::field::traits`, and `StaticFormat` from `cgp::core::base::traits`.
- **The order counts.** `Product![A, B]` and `Product![B, A]` are different types.
- **A list of one entry is still a list.** `Product![A]` is `Cons<A, Nil>`, and not `A`.
- **Names and markers take no space** in the running program. A `product![..]` value is as large as
  its entries.
- **Rust limits the depth of a type** to 128. So the name of a field can have up to 126 characters,
  and a list about 120 entries. A crate can raise its `recursion_limit`.

## The constructs

You write these in your own code:

| Construct | What it does |
| --- | --- |
| [`Symbol!`](./symbol.md) | Writes a name as a type |
| [`Product!` and `product!`](./product.md) | Write a list of types, and a value of it |
| [`Sum!`](./sum.md) | Writes a choice between types |
| [`PhantomData`](./phantom_data.md) | Passes a type to a function that needs no value |
| [`Index`](./index_type.md) | Names a field of a tuple struct by its position |
| [`Life`](./life.md) | Stands for a lifetime in a check |
| [`StaticString`](./static_string.md) | Gives the text of a name |

These stand behind them. You meet them in errors, and in code that walks a list:

| Construct | What it does |
| --- | --- |
| [`Field`](./field.md) | Holds a value together with its name |
| [`Cons`](./cons.md) | One entry of a `Product!`, and the rest |
| [`Nil`](./nil.md) | The end of a `Product!`, a name, or a path |
| [`Either`](./either.md) | The first choice of a `Sum!`, or one of the rest |
| [`Void`](./void.md) | The end of a `Sum!` |
| [`Chars`](./chars.md) | One character of a name, and the rest |
| [`StaticFormat`](./static_format.md) | Writes a name into a formatter |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
