---
title: '#[cgp_auto_getter] — a getter trait'
description: 'Define a Rust trait whose methods read fields, and implement it for every CGP context that has them: return types, other types, associated types.'
sidebar_label: '#[cgp_auto_getter]'
sidebar_position: 3
slug: /reference/macros/cgp_auto_getter
---

# `#[cgp_auto_getter]`

`#[cgp_auto_getter]` implements a trait for every type with the right [fields](./index.md). Each
method of the trait reads the field with its name. In [Context-Generic Programming (CGP)](/docs/),
such a trait is called a [getter trait](/docs/reference/glossary#getter-trait).

```rust
use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

fn print_name<T: HasName>(value: &T) {
    println!("{}", value.name());
}
```

`Person` has the trait, and nothing has to be wired. To read a field in one function, an
[`#[implicit]`](./implicit.md) argument needs no trait at all.

## Forms

The macro stands on a trait and takes no argument. The trait can have several methods, and
parameters of its own. [`#[extend]`](../dependencies/extend.md) and
[`#[use_type]`](../abstract-types/use_type.md) work as on a
[component](../components/cgp_component.md).

A type without the field can implement the trait by hand:

```rust
pub struct Employee {
    pub full_name: String,
}

impl HasName for Employee {
    fn name(&self) -> &str {
        &self.full_name
    }
}
```

### Return types

| Return type | The field |
| --- | --- |
| `&T` | `T` |
| `&str` | `String` |
| `&[T]` | Any type with `AsRef<[T]>`, such as `Vec<T>` |
| `Option<&T>`, `Option<&str>` | `Option<T>`, `Option<String>` |
| [`MRef<'_, T>`](./mref.md) | `T` |
| An owned `T` | `T`, with `Copy` |

For an owned `T`, the expansion makes the copy with the function `copy_value`.

The table is similar to that of [`#[implicit]`](./implicit.md#the-type-of-the-argument). One
difference is an [open bug](#errors): a getter for `&str` reads only a `String`.

Under `&mut self`, a method can return `&mut T`, `&mut str`, `&mut [T]`, `Option<&mut T>`, or
`Option<&mut str>`. Every read is mutable then, also one that returns a `&T`.

### A field of another type

A method can take a borrow of another type in place of `self`:

```rust
#[cgp_auto_getter]
#[use_type(HasRequestType.Request, HasUserIdType.UserId)]
pub trait HasSender {
    fn sender(request: &Request) -> &UserId;
}
```

The field `sender` then belongs to the request type of the context, and the call is
`App::sender(&request)`. When the request is an argument of your function,
[`#[implicit(in request)]`](./implicit.md#a-field-of-another-argument) does the same without a
trait.

### The type of the field {#a-type-inferred-from-the-field}

A trait with one method can leave the type to the field. The associated type gives it a name:

```rust
use core::fmt::Display;

#[cgp_auto_getter]
pub trait HasTitle {
    type Title: Display;

    fn title(&self) -> &Self::Title;
}
```

Callers know only that the title can be displayed. Put each condition on the type itself, as
`Display` here, because a `where` clause of the trait cannot name it.

### A tag

A method can take a second argument of the type `PhantomData<T>`. It has no effect on the read, and
lets a call choose a parameter of the trait.

## Expansion

The trait stays as it is, and one impl follows:

```rust
impl<__Context__> HasName for __Context__
where
    __Context__: HasField<Symbol!("name"), Value = String>,
{
    fn name(&self) -> &str {
        AsRef::as_ref(HasField::get_field(self, PhantomData::<Symbol!("name")>))
    }
}
```

With an associated type, the impl has a parameter that the field decides:

```rust
impl<__Context__, __Type__> HasTitle for __Context__
where
    __Type__: Display,
    __Context__: HasField<Symbol!("title"), Value = __Type__>,
{
    type Title = __Type__;

    fn title(&self) -> &Self::Title {
        HasField::get_field(self, PhantomData::<Symbol!("title")>)
    }
}
```

## Errors

**An owned return without `Copy`.** A getter never clones. `fn name(&self) -> String` fails with
`E0277`. Return a borrow, and clone it at the call.

**A written lifetime.** `fn label(&self) -> &'static str` is still a borrow of the field, and fails
with `lifetime may not live long enough`. For a field that holds a `&'static str`, give the type a
name, as `type Label = &'static str;`, and return `Label`. The getter then copies the value.

**Forms that have no effect.** The macro accepts a default body and never uses it. A type without
the field does not get the trait. The attributes of a component, such as `#[prefix]`, do nothing
either, because the trait is no component. Use [`#[cgp_getter]`](./cgp_getter.md) for these.

**Two open bugs:**

- A `&str` getter reads only a `String`. On a `Box<str>`, `cargo cgp check` says that the field "has
  type `Box<str>`, but `String` is required". Return `&Box<str>`, or implement the trait by hand.
- `fn port(&mut self) -> Option<&u16>` fails with `E0308`, `types differ in mutability`. Take
  `&self`, or return `Option<&mut u16>`.

Source:
[`cgp_auto_getter/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/cgp_auto_getter)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
