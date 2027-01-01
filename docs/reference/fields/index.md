---
title: 'Reading the fields of a context'
description: 'Read a field of a CGP context by borrow, copy, or clone, from a function argument or a getter trait: #[implicit], HasField, and the providers.'
sidebar_label: 'Overview'
sidebar_position: 0
---

# Fields

Code in [Context-Generic Programming (CGP)](/docs/) is written for many types at once, and cannot
write `self.width` for all of them. The constructs on this page read a field of such a type by its
name.

## Example

`describe` needs a name and two numbers. Each argument with `#[implicit]` is read from the field of
the same name:

```rust
use cgp::prelude::*;

#[cgp_fn]
pub fn describe(
    &self,
    #[implicit] name: &str,
    #[implicit] width: f64,
    #[implicit] height: f64,
) -> String {
    format!("{name}: {}", width * height)
}

#[derive(HasField)]
pub struct Window {
    pub name: String,
    pub width: f64,
    pub height: f64,
}
```

`Window` derives `HasField`, which makes its fields available. The caller passes nothing:

```rust
let window = Window { name: "Kitchen".to_owned(), width: 2.0, height: 1.5 };

assert_eq!(window.describe(), "Kitchen: 3");
```

Every other struct with these three fields and the derive has `describe` as well. [Implicit
arguments](/docs/concepts/implicit-arguments) explains the idea, and [Hello
World](/docs/tutorials/hello) builds a first program with it.

## Borrow, copy, and clone

The type of the argument decides what happens to the field:

| Argument | The field is | It has to be |
| --- | --- | --- |
| `#[implicit] name: &str` | borrowed | a `String`, a `Box<str>`, or another type with `AsRef<str>` |
| `#[implicit] tags: &Vec<String>` | borrowed | a `Vec<String>` |
| `#[implicit] width: f64` | copied | an `f64` |
| `#[implicit(CloneField)] name: String` | cloned | a `String` |

A copy is only for a type with `Copy`. A clone can cost time and memory, so the code has to name it.
Most bodies only read the field, and a borrow is enough for them. The page of
[`#[implicit]`](./implicit.md#forms) has all forms, with slices, options, and `&mut`.

## A field as a bound

An `#[implicit]` argument stands for a bound on the type. An argument `width: &f64` asks for this:

```rust
Self: HasField<Symbol!("width"), Value = f64>
```

[`Symbol!("width")`](../type-level/symbol.md) is the name of the field, written as a type. So the
compiler finds the field, and the running program searches for nothing. `#[derive(HasField)]` writes
one such impl for each field of a struct. You meet `HasField` in errors and expansions, and seldom
write it yourself.

## Arguments and getter traits

A getter trait makes a field available as a method:

```rust
#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}
```

`Window` has this trait too, because it has the field. For one function, an argument is shorter,
since there is no trait to define. The trait is for code that has to ask for the name itself, as in
`#[uses(HasName)]` or `fn print_name<T: HasName>(value: &T)`. A type without the field can then
implement `HasName` by hand.

## When to use it

Start with an `#[implicit]` argument, and take another construct for one of these needs:

| You need | Use |
| --- | --- |
| A field of the type that the method is called on | [`#[implicit]`](./implicit.md) |
| A field of another argument | [`#[implicit(in request)]`](./implicit.md#a-field-of-another-argument) |
| A field with another name than the argument | `#[implicit(..)]` with [`UseField`](./use_field.md) |
| A field inside a field | Two arguments, or [`ChainGetters`](./chain_getters.md) |
| A trait that other code can ask for | [`#[cgp_auto_getter]`](./cgp_auto_getter.md) |
| A field of a value that the body computes | [`#[cgp_auto_getter]`](./cgp_auto_getter.md) |
| A value that each type stores under its own name, or computes | [`#[cgp_getter]`](./cgp_getter.md) |
| A value that some types store and others build | A getter that returns [`MRef`](./mref.md) |

Code that knows the concrete type needs none of this. It writes `config.host`.

## Rules for the group

- **Imports:** the attributes, the macros, and the derive are in the prelude. The providers, such as
  `CloneField` and `UseField`, come from `cgp::core::field::impls`. The traits, such as `HasField`,
  come from `cgp::core::field::traits`, and `MRef` from `cgp::core::field::types`.
- **The name has to match.** A field `title` does not serve an argument `name`. [`cargo cgp
  check`](/docs/tooling/cargo-cgp/check) says which field is missing:

  ```text
  error[E0599]: [CGP-E003] missing field `name` on `Door`
  ```

- **So does the type.** An argument `age: u8` does not read a field of the type `u32`.
- **Pointers work.** A `Box<Window>`, an `Arc<Window>`, and a lock guard have [the fields of
  `Window`](./has_field.md#reading-through-a-pointer).

## The constructs

You write these in your own code:

| Construct | What it does |
| --- | --- |
| [`#[implicit]`](./implicit.md) | Reads an argument from a field |
| [`#[derive(HasField)]`](./derive_has_field.md) | Makes the fields of a struct available |
| [`#[cgp_auto_getter]`](./cgp_auto_getter.md) | Implements a getter trait for each type with the field |
| [`#[cgp_getter]`](./cgp_getter.md) | Defines a getter whose field each type chooses |
| [`MRef`](./mref.md) | Holds a borrowed or an owned value |

These providers say which field is read, and how. They stand in an `#[implicit(..)]`, or in the
table of a type with a `#[cgp_getter]`:

| Construct | What it does |
| --- | --- |
| [`UseField`](./use_field.md) | Reads the field with a given name |
| [`UseFields`](./use_fields.md) | Reads for each method the field with its name |
| [`UseFieldRef`](./use_field_ref.md) | Reads a field through its `AsRef` |
| [`ChainGetters`](./chain_getters.md) | Reads a field inside another field |
| [`CopyField`](./copy_field.md) | Copies a field |
| [`CloneField`](./clone_field.md) | Clones a field |

The traits behind them appear in expansions and errors. You need them to write a getter provider of
your own:

| Construct | What it does |
| --- | --- |
| [`HasField`](./has_field.md) | Borrows a field of a type |
| [`HasFieldMut`](./has_field_mut.md) | Borrows a field mutably |
| [`FieldGetter`](./field_getter.md) | The same as `HasField`, for a provider |
| [`MutFieldGetter`](./mut_field_getter.md) | The same as `HasFieldMut`, for a provider |
| [`ValueGetter`](./value_getter.md) | Returns an owned value |
| [`FieldMapper`](./field_mapper.md) | Reads through a field into what it holds |
| [`OptionAsRef`](./option_as_ref.md) | Borrows the value in an `Option` |

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
