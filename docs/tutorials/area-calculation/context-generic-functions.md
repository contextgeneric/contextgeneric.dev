---
title: 'Context-generic functions: read fields as arguments'
sidebar_label: 'Context-Generic Functions'
sidebar_position: 1
description: 'Use #[cgp_fn] and #[implicit] to turn plain Rust functions into ones that read their arguments from the fields of any struct that has them.'
---

# Context-Generic Functions

The [introduction to this series](/docs/tutorials/area-calculation) ended with a wish: a function
should take its values from `self`, on any struct that has them. [Context-Generic
Programming](/docs/) (CGP) has such functions. In this tutorial, we write the area of a rectangle as
one, and use it on two structs that know nothing of each other.

Start a project with `cargo new area`, and add `cgp` to its `Cargo.toml`:

```toml title="Cargo.toml"
[dependencies]
cgp = "0.8.0"
```

All code goes into `src/main.rs`, below this import. Lines with `assert_eq!` go into `main`, so the
program stops with a message if a number is wrong:

```rust title="src/main.rs"
use cgp::prelude::*;
```

## The first function

This is the plain `rectangle_area` with three additions:

```rust
#[cgp_fn]
pub fn rectangle_area(
    &self,
    #[implicit] width: f64,
    #[implicit] height: f64,
) -> f64 {
    width * height
}
```

- `#[cgp_fn]` makes the function a method, for more than one type.
- `&self` is the value that the method is called on. Such a value is called a **context**, and its
  type stays open.
- `#[implicit]` marks an **implicit argument**. The caller does not pass it. It is read from the
  field of `self` with the same name.

The body is the same as before. To call it, we need a struct with the two fields:

```rust
#[derive(HasField)]
pub struct PlainRectangle {
    pub width: f64,
    pub height: f64,
}
```

The derive `HasField` lets CGP read the fields by their names. With it, the struct has the method:

```rust
let rectangle = PlainRectangle {
    width: 2.0,
    height: 3.0,
};

let area = rectangle.rectangle_area();
assert_eq!(area, 6.0);
```

## Calling another function

The scaled area builds on the plain one. In the new form, it asks only for the value that it uses
itself:

```rust
#[cgp_fn]
#[uses(RectangleArea)]
pub fn scaled_rectangle_area(
    &self,
    #[implicit] scale_factor: f64,
) -> f64 {
    self.rectangle_area() * scale_factor * scale_factor
}
```

The attribute `#[uses(RectangleArea)]` says that the function calls `rectangle_area`, much as a
`use` line imports a name. `#[cgp_fn]` generates a trait for each function, and the trait has the
function's name in CamelCase.

The width and the height are gone from this function. If `rectangle_area` needs another field one
day, `scaled_rectangle_area` stays as it is.

It needs a struct with a scale factor. We leave `PlainRectangle` alone, and write a second one:

```rust
#[derive(HasField)]
pub struct ScaledRectangle {
    pub scale_factor: f64,
    pub width: f64,
    pub height: f64,
}
```

Both functions work on it:

```rust
let rectangle = ScaledRectangle {
    scale_factor: 2.0,
    width: 3.0,
    height: 4.0,
};

let area = rectangle.rectangle_area();
assert_eq!(area, 12.0);

let scaled_area = rectangle.scaled_rectangle_area();
assert_eq!(scaled_area, 48.0);
```

Notice that the two structs exist side by side, and neither mentions the other or the functions.
Each struct gets the functions whose fields it has. `rectangle_area` therefore works on both, and
`scaled_rectangle_area` only on `ScaledRectangle`.

## A function without implicit arguments

Some functions read no field themselves, and only call others. Take one that prints the area. As a
method, it would belong to one struct:

```rust
impl PlainRectangle {
    pub fn print_rectangle_area(&self) {
        println!("The area of the rectangle is {}", self.rectangle_area());
    }
}
```

For `ScaledRectangle`, we would have to write the same lines again:

```rust
impl ScaledRectangle {
    pub fn print_rectangle_area(&self) {
        println!("The area of the rectangle is {}", self.rectangle_area());
    }
}
```

`#[cgp_fn]` with `#[uses]` replaces both, and every struct after them:

```rust
#[cgp_fn]
#[uses(RectangleArea)]
pub fn print_rectangle_area(&self) {
    println!("The area of the rectangle is {}", self.rectangle_area());
}
```

Every type with a `rectangle_area` now has a `print_rectangle_area`. Call it on the last rectangle,
as `rectangle.print_rectangle_area();`, and run the program:

```text
$ cargo run -q
The area of the rectangle is 12
```

## How it works

*This part is optional. It shows the plain Rust that the macros stand for. The [next
tutorial](/docs/tutorials/area-calculation/static-dispatch) does not depend on it.*

`#[cgp_fn]` turns `rectangle_area` into roughly this code:

```rust
pub trait RectangleArea {
    fn rectangle_area(&self) -> f64;
}

pub trait RectangleFields {
    fn width(&self) -> &f64;

    fn height(&self) -> &f64;
}

impl<Context> RectangleArea for Context
where
    Self: RectangleFields,
{
    fn rectangle_area(&self) -> f64 {
        let width = *self.width();
        let height = *self.height();

        width * height
    }
}
```

The trait `RectangleArea` has the function without its implicit arguments. `RectangleFields` is a
[getter trait](/docs/reference/glossary#getter-trait) for the two fields. The last part is a
[blanket implementation](/docs/reference/glossary#blanket-implementation), which covers every type
that gives out a width and a height. In its body, each implicit argument becomes a `let` line, and
our own code follows unchanged.

For `PlainRectangle`, `#[derive(HasField)]` then does the work of this implementation:

```rust
impl RectangleFields for PlainRectangle {
    fn width(&self) -> &f64 {
        &self.width
    }

    fn height(&self) -> &f64 {
        &self.height
    }
}
```

### Borrowed and owned arguments

The getters return references, and the `*` in the `let` lines copies the numbers out. An owned
implicit argument such as `width: f64` is always copied from its field, so the field's type must be
`Copy`. An argument can also be a reference, and then nothing is copied:

```rust
#[cgp_fn]
pub fn rectangle_area(
    &self,
    #[implicit] width: &f64,
    #[implicit] height: &f64,
) -> f64 {
    (*width) * (*height)
}
```

For two numbers, the owned form is easier to read and just as cheap. A reference suits a field that
cannot be copied, such as a `String` or a `Vec`. [Implicit
arguments](/docs/concepts/implicit-arguments#owned-and-borrowed-arguments) has the third case, a
field that is cloned.

### The cost and the trait behind it

The expansion holds only traits and implementations. The compiler resolves them while it compiles
the program, and reading an implicit argument is as cheap as reading the field in a method. *Hello
World* goes through [the same point](/docs/tutorials/hello#what-it-costs-to-run) with one field.

The real code differs from ours in one way. If every function had a getter trait of its own, each
struct would have to implement all of them. CGP uses [one trait for every
field](/docs/tutorials/hello#one-trait-for-every-field), `HasField`, and the derive implements it
for each field of a struct. This is why the functions and the structs can come from different
crates.

### Comparison with Scala

Readers who know Scala may think of its implicit parameters, which the compiler also fills in. The
two differ in where the value comes from:

- **Scala looks for a type.** It takes a value of the right type from the scope of the caller, such
  as a definition or an import.
- **CGP looks for a field.** `#[implicit] width: f64` is always the field `width` of `self`. To find
  the source of the value, you look at the struct.

In a chain of CGP functions, no layer has to pass on or name the fields that the layers below it
need. [Implicit parameters](/docs/comparisons/implicit-parameters) compares the two in detail.

### The expansion of a function that calls another

`scaled_rectangle_area` expands in the same way:

```rust
pub trait ScaledRectangleArea {
    fn scaled_rectangle_area(&self) -> f64;
}

pub trait ScaleFactorField {
    fn scale_factor(&self) -> &f64;
}

impl<Context> ScaledRectangleArea for Context
where
    Self: RectangleArea + ScaleFactorField,
{
    fn scaled_rectangle_area(&self) -> f64 {
        let scale_factor = *self.scale_factor();

        self.rectangle_area() * scale_factor * scale_factor
    }
}
```

The bound `Self: RectangleArea` comes from `#[uses(RectangleArea)]`. Both bounds stand on the
implementation, and the trait `ScaledRectangleArea` does not show them. Such a bound is an
[impl-side dependency](/docs/reference/glossary#impl-side-dependency). It lets a caller use the
function without a word on what the function needs.

## The next step

One function now serves every rectangle. A circle has an area too, though, and no width. In [Static
Dispatch](/docs/tutorials/area-calculation/static-dispatch), we look for one trait that covers both,
and run into a rule of Rust that stands in the way.

---

*This page was drafted by the author and revised by an AI agent from the CGP knowledge base. Its
examples were verified by compiling them. See [How AI is used in this
project](/docs/ai/disclaimer#blog-posts-and-tutorials).*
