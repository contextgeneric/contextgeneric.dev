---
title: '#[implicit] — an argument from a field'
description: 'Read a function argument from a field of the CGP context or of another argument: the argument types, getters, sources, rules, and expansion.'
sidebar_label: '#[implicit]'
sidebar_position: 1
slug: /reference/attributes/implicit
---

# `#[implicit]`

`#[implicit]` reads an argument from a [field](./index.md) of the type that the method is called on,
which is called the context in [Context-Generic Programming (CGP)](/docs/). The caller does not pass
it.

```rust
#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}
```

Any struct with these two fields and [`#[derive(HasField)]`](./derive_has_field.md) has the method
`rectangle_area()`.

## Forms

The attribute stands on an argument of a [`#[cgp_fn]`](../functions/cgp_fn.md), of a method in a
[`#[cgp_impl]`](../components/cgp_impl.md) block, or of a function in a
[`#[cgp_module]`](../functions/cgp_module.md):

| Argument | What it reads |
| --- | --- |
| `#[implicit] name: &str` | The field `name` of the context |
| `#[implicit(CloneField)] name: String` | The same field, through a [getter](#getters) |
| `#[implicit(in request)] name: &str` | The field `name` of [the argument `request`](#a-field-of-another-argument) |
| `#[implicit(CloneField in request)] name: String` | That field, through a getter |

The argument and the field have the same name. For a field `type`, write `r#type: &str`.

### The type of the argument

The type decides how the field is read, and which type the field needs:

| Argument | The field |
| --- | --- |
| An owned `T`, such as `f64` or `(u8, u8)` | `T`, with `Copy` |
| `&T` | `T` |
| `&str` | Any type with `AsRef<str>`, such as `String`, `Box<str>`, or `&str` |
| `&[T]` | Any type with `AsRef<[T]>`, such as `Vec<T>` or `[T; 3]` |
| `Option<&T>` | `Option<T>` |
| `Option<&str>` | An `Option` of any type with `AsRef<str>` |
| [`MRef<'_, T>`](./mref.md) | `T` |
| `&mut T` | `T` |
| `&mut str`, `&mut [T]` | Any type with `AsMut<str>` or `AsMut<[T]>` |
| `Option<&mut T>`, `Option<&mut str>` | `Option<T>`, `Option<String>` |

The macro decides by the written form, since it cannot look up a name. This matters for a few types:

- **An alias hides a reference.** With `type Label = &'static str;`, an argument `label: Label` is
  read as an owned value. Use this to read a `&'static str` field as it is, because the macro takes
  `label: &'static str` as a borrow of the field, which does not live long enough.
- **An option of an unsized type is refused,** as `Option<&[u8]>`. The message names the form to
  write, here `Option<&Vec<u8>>`.
- **`&Path` compiles, and no struct can have the field.** A field cannot be a `Path`. Write
  `&PathBuf`.

### Getters

A getter in the attribute says how to read the field. Use it to clone a field, or to read one with
another name or inside another field:

```rust
use cgp::core::field::impls::{CloneField, UseField};
use cgp::prelude::*;

#[cgp_fn]
pub fn greeting(
    &self,
    #[implicit(CloneField)] title: String,
    #[implicit(UseField<Symbol!("first_name")>)] name: &String,
) -> String {
    title + " " + name
}
```

An owned argument takes a [`ValueGetter`](./value_getter.md), such as
[`CloneField`](./clone_field.md), and a `&T` takes a [`FieldGetter`](./field_getter.md), such as
[`UseField`](./use_field.md). To copy a field of another name, put one into the other, as
`CopyField<UseField<Symbol!("first_name")>>`. The other argument types take no getter, and the
message names the one to use. For `&str`, it is `&String`.

### A field of another argument {#a-field-of-another-argument}

`in request` reads the field from the argument `request`, whose type can be a parameter or an
[abstract type](../abstract-types/index.md):

```rust
#[cgp_fn]
#[use_type(HasUserIdType.UserId)]
pub fn is_recipient<Request>(
    &self,
    user: &UserId,
    request: &Request,
    #[implicit(in request)] recipient: &UserId,
) -> bool
where
    UserId: PartialEq,
{
    user == recipient
}
```

- **The argument has to stand earlier** in the list. It can be a `&T`, a `&mut T`, a `T`, or a
  pointer such as `Arc<T>`. The read itself is a borrow, a copy, or a clone, and never `&mut`.
- **It can be an implicit argument too.** A chain of them reads a nested field, as in
  `config: &Config` and then `#[implicit(in config)] host: &str`. The page of
  [`#[impl_generics]`](../dependencies/impl_generics.md#forms) has an example.
- **Its type has to name each lifetime.** Write `request: &Request<'a>`, and not `&Request<'_>`.
- **A result that borrows from it needs the lifetime as well,** because Rust ties a `&` without one
  to `&self`:

  ```rust
  #[cgp_fn]
  pub fn host_of<'a, Config>(
      &self,
      config: &'a Config,
      #[implicit(in config)] host: &String,
  ) -> &'a String {
      host
  }
  ```

  The lifetime is then a parameter of the trait, so a bound on it is
  `App: for<'a> HostOf<'a, Config>`.

- **`&self` can be left out** when every implicit argument has such a source. The function is then
  called on the type, as `App::host_of(&config)`.

### Rules

- **The argument is a plain name,** and not a pattern or a `mut count`. Bind the value again in the
  body.
- **Each argument needs a name of its own.** Of two arguments called `name`, the body sees only the
  later one, with at most a warning about an unused variable. To read the field `name` of both
  `self` and `user`, rename one of them:
  `#[implicit(UseField<Symbol!("name")> in user)] user_name: &String`.
- **The function takes `&self` or `&mut self`.** A `self` by value is an [open bug](#errors).
- **A `&mut` argument needs `&mut self`,** and no other argument can be read from `self` beside it.
  Under `&mut self`, any number of shared reads is fine.

## Expansion

Each argument becomes a bound on the impl, and a `let` at the start of the body. This function has a
borrow, an owned value, and a field of another argument:

```rust
#[cgp_fn]
pub fn log_line<Request>(
    &self,
    request: &Request,
    #[implicit] prefix: &str,
    #[implicit] level: u8,
    #[implicit(in request)] path: &String,
) -> String {
    format!("{prefix} {level} {path}")
}
```

It becomes:

```rust
pub trait LogLine<Request> {
    fn log_line(&self, request: &Request) -> String;
}

impl<__Context__, Request> LogLine<Request> for __Context__
where
    Self: HasField<Symbol!("prefix"), Value: AsRef<str>>,
    CopyField: ValueGetter<Self, Symbol!("level"), Value = u8>,
    Request: HasField<Symbol!("path"), Value = String>,
{
    fn log_line(&self, request: &Request) -> String {
        let prefix: &str =
            AsRef::as_ref(HasField::get_field(self, PhantomData::<Symbol!("prefix")>));
        let level: u8 =
            <CopyField as ValueGetter<Self, Symbol!("level")>>::get_value(self, PhantomData);
        let path: &String = HasField::get_field(request, PhantomData::<Symbol!("path")>);

        format!("{prefix} {level} {path}")
    }
}
```

The methods of one `#[cgp_impl]` block share an impl, so each of them needs the fields of the others
to be there.

## Formal grammar

In the Rust Reference's [notation](https://doc.rust-lang.org/reference/notation.html), the argument
of the attribute is:

```text
ImplicitArgs -> ( Getter Source? | Source )?

Getter       -> Type

Source       -> `in` IDENTIFIER
```

## Errors

**An owned value of a type without `Copy`.** `#[implicit] name: String` compiles, and each use of
the function fails. The compiler reports an unmet bound on `ValueGetter`.
[`cargo cgp check`](/docs/tooling/cargo-cgp/check) names the cause and both ways out:

```text
error[E0599]: [CGP-E003] the field `name` of `Person` is read by value, and `String` is not `Copy`
```

**A getter of the other kind.** `#[implicit(UseField<Symbol!("age")>)] years: u8` also fails at each
use, with ``the trait bound `UseField<Symbol!("age")>: ValueGetter<..>` is not satisfied``. Write
`CopyField<UseField<Symbol!("age")>>` for an owned value.

**Two types for one field in a block.** With `count: u32` in one method and `count: u64` in another,
the provider fails with `E0284`, `type annotations needed`. Read the field in one type, and convert
it in the body.

**A parameter of the method, or a type that the block sets.** In a `#[cgp_impl]`, the bound stands
on the impl. An argument `value: &T` for a `fn read<T>` fails with `E0425`, and
`count: Self::Output`, for a `type Output = u32` of the block, with `E0275`. Put the parameter on
the component, and write `u32`.

**Two open bugs:**

- Under a `self` by value, each read from `self` fails with `E0308`. Read the field in another
  function that takes `&self`.
- An owned argument beside a `&mut` one is refused, although it would not conflict. Take the owned
  value in one function, and pass it to a second one that has the `&mut` argument.

Source:
[`implicits/`](https://github.com/contextgeneric/cgp/tree/main/crates/macros/cgp-macro-core/src/types/implicits)

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
