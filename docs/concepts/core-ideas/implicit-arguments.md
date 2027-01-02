---
title: 'Read context values without extra parameters'
sidebar_label: 'Implicit arguments'
sidebar_position: 4
slug: /concepts/implicit-arguments
description: 'How a Rust function reads the fields of any struct as if they were arguments, when a field is borrowed, copied, or cloned, and what the macro writes.'
---

# Implicit arguments

The area of a rectangle needs a width and a height, and a rectangle has both as fields. In
[Context-Generic Programming (CGP)](/docs/), a function asks for them in its list of arguments, and
the caller does not pass them:

```rust
#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

#[derive(HasField)]
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
}

pub fn print_area(rectangle: &Rectangle) {
    println!("{}", rectangle.rectangle_area());
}
```

An argument with `#[implicit]` is read from the field with the same name. The derive `HasField`
makes the fields of a struct available for this.

## One function for every struct with the fields

`rectangle_area` does not mention `Rectangle`. Any struct with a `width` and a `height` of type
`f64` has the method, whatever else is in it:

```rust
#[derive(HasField)]
pub struct Picture {
    pub title: String,
    pub width: f64,
    pub height: f64,
}
```

`picture.rectangle_area()` works without another line of code. An ordinary function with two
parameters could compute the same area, but each caller would have to take the two numbers out of
its struct and pass them. With more values and more layers of functions, such lists of parameters
grow. Here, each function names only what it uses itself.

The type on which the method is called is the [context](/docs/reference/glossary#context). It can
be a small value such as a `Rectangle`, or the struct of a whole application with its settings.

## Implicit arguments in a provider

Implicit arguments work in the same way in a [provider](/docs/reference/glossary#provider), which is
one of several implementations of a trait:

```rust
#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetByName)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }
}
```

The trait `CanGreet` has no `name`. Another provider can greet without one, and a context that uses
it does not need the field. So the field is a requirement of `GreetByName` and not of the trait, as
[Impl-side dependencies](./impl-side-dependencies.md) explains.

## Borrow, copy, and clone {#owned-and-borrowed-arguments}

The type of the argument says how the field is read:

```rust
use cgp::core::field::impls::CloneField;

#[cgp_fn]
pub fn describe(
    &self,
    #[implicit] title: &str,
    #[implicit] tags: &Vec<String>,
    #[implicit] width: f64,
    #[implicit(CloneField)] author: String,
) -> String {
    format!("{title} ({width} cm) by {author}: {tags:?}")
}
```

- **`title` and `tags` are borrowed.** A `&str` reads a `String`, and also other types that hold
  text, such as a `Box<str>`.
- **`width` is copied.** An argument that is not a reference needs a field with `Copy`, such as a
  number.
- **`author` is cloned,** because the argument says so with `CloneField`. Without it, a struct whose
  `author` is a `String` does not get the method. A clone can cost time and memory, so it has to be
  visible in the code.

Most functions only read a value, and a borrow is enough for them.

## A field of another argument

Not every value belongs to the context. A server holds its settings, and the data of a request comes
as an argument. An implicit argument can read from that argument, which it names with `in`:

```rust
#[cgp_fn]
pub fn is_admin<Request>(
    &self,
    #[implicit] admin: &str,
    request: &Request,
    #[implicit(in request)] user: &str,
) -> bool {
    user == admin
}
```

`admin` is a field of the server, and `user` one of the request. The caller writes
`server.is_admin(&request)`. The function works for every type of request that has a `user`, just as
it works for every server with an `admin`.

## What the macro writes

The compiler cannot look up a field by its name in a type that it does not know. CGP therefore turns
the name into a type, and uses a trait with the name as its parameter. Written by hand,
`GreetByName` looks like this:

```rust
use cgp::core::field::traits::HasField;

#[cgp_impl(new GreetByName)]
impl Greeter
where
    Self: HasField<Symbol!("name"), Value: AsRef<str>>,
{
    fn greet(&self) -> String {
        let name: &str = self.get_field(PhantomData::<Symbol!("name")>).as_ref();

        format!("Hello, {name}!")
    }
}
```

`Symbol!("name")` is the name as a type. The bound says that the context has a field `name`, and
that the field can be read as a `str`. `#[derive(HasField)]` writes the matching impl for each field
of a struct. `PhantomData` carries the name to the call, so that Rust chooses the right one of these
impls.

The macro writes the bound and the read for each implicit argument, and removes the argument from
the method. Because the field is chosen by its type-level name, the compiler finds it at compile
time. The running program reads the field directly.

## When a getter trait is useful

A trait with a method such as `fn name(&self) -> &str` also gives generic code a field. The macro
[`#[cgp_auto_getter]`](/docs/reference/macros/cgp_auto_getter) implements it for every struct that
has the field. This takes more code than an argument, and is worth it in a few cases. One is code
that has to ask for the name as part of its own interface. Another is a value that is not an
argument, such as the result of a call. The [reference on fields](/docs/reference/fields) has the
full list.

A field that several functions need is not a reason for a getter trait. Each of them can have the
same implicit argument.

## What it costs

- **The name of a field becomes part of the contract.** Renaming `name` breaks every provider that
  reads it. The error appears where a context uses such a provider, and the struct does not list who
  reads its fields.
- **The call does not show what it needs.** `app.greet()` looks the same with and without a field
  `name`. To find the requirement, look at the provider.
- **Rust compares the name and the type, and not the meaning.** A `width` in metres and a `width` in
  pixels are the same to it if both are an `f64`. A type of its own for each unit prevents this.

## Where to go next

- [Impl-side dependencies](./impl-side-dependencies.md) explains why the needs of a provider stay
  out of its trait.
- [Abstract types](./abstract-types.md) does for a type what an implicit argument does for a value.
- [Hello World](/docs/tutorials/hello) builds a first program with implicit arguments.
- *Comparison:* [Implicit parameters](/docs/comparisons/implicit-parameters) compares them with
  Scala's `using` and Haskell's `ImplicitParams`.

---

*This page was written by an AI agent from the CGP knowledge base. Its content was verified against
the library's source. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
