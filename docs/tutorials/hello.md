---
title: 'Hello World: one function for many structs'
sidebar_label: 'Hello World Tutorial'
sidebar_position: 2
description: 'Write your first Context-Generic Programming code in Rust: a greet function that reads a name from a field and works on two different structs.'
---

# Hello World Tutorial

A method in Rust is usually written for one type. With [Context-Generic Programming](/docs/) (CGP),
a function can name the field that it reads instead, and every struct with this field gets the
method.

In this tutorial, we will write such a function, one step at a time. It greets a person by name, and
works on two different structs. You need basic Rust, and no knowledge of CGP. An optional part at
the end shows the plain Rust behind the program.

## Set up the project

Start a new project with `cargo new hello`, and add the [`cgp` crate](https://crates.io/crates/cgp)
to its `Cargo.toml`:

```toml title="Cargo.toml"
[dependencies]
cgp = "0.8.0"
```

Every module that uses CGP imports its prelude. Our program fits in one file, so this line goes at
the top of `src/main.rs`:

```rust title="src/main.rs"
use cgp::prelude::*;
```

## Write the function

The function prints a greeting:

```rust
#[cgp_fn]
pub fn greet(&self, #[implicit] name: &str) {
    println!("Hello, {name}!");
}
```

Three things differ from an ordinary function:

- `#[cgp_fn]` makes a method of it, for more than one type.
- `&self` is the value that the method is called on. We do not say which type it has.
- `#[implicit]` marks `name` as an **implicit argument**. The caller does not pass it. It is read
  from the field `name` of `self`.

## Greet a person

Now we need a struct with a name:

```rust
#[derive(HasField)]
pub struct Person {
    pub name: String,
}
```

The derive `HasField` lets CGP read the fields of the struct by their names. That is all that
`Person` needs, and `main` can greet someone:

```rust
fn main() {
    let person = Person {
        name: "Alice".to_owned(),
    };

    person.greet();
}
```

Run the program:

```text
$ cargo run -q
Hello, Alice!
```

We called `greet` without an argument, and it found the name in the field of `person`.

## Greet another type

So far, a method written for `Person` would do the same. The difference shows with a second struct.
Programs often describe one thing with several types, each with the fields that one part of the
program needs. This one also has an age:

```rust
#[derive(HasField)]
pub struct PersonWithAge {
    pub name: String,
    pub age: u8,
}
```

Greet a person of each type:

```rust
fn main() {
    let alice = Person {
        name: "Alice".to_owned(),
    };

    alice.greet();

    let bob = PersonWithAge {
        name: "Bob".to_owned(),
        age: 32,
    };

    bob.greet();
}
```

```text
$ cargo run -q
Hello, Alice!
Hello, Bob!
```

Notice that `greet` has not changed, and that neither struct mentions it. The function asks for a
`name` and nothing else, so the `age` does not matter to it. A struct without a `name` does not get
the method, and a call to `greet` on it does not compile.

## Behind the scenes

*This part is optional. It shows what the two macros stand for.*

In plain Rust, we could write the function with two traits:

```rust
pub trait HasName {
    fn name(&self) -> &str;
}

pub trait Greet {
    fn greet(&self);
}

impl<T> Greet for T
where
    T: HasName,
{
    fn greet(&self) {
        println!("Hello, {}!", self.name());
    }
}
```

`HasName` is a [getter trait](/docs/reference/glossary#getter-trait), which a type implements to
give out its name. `Greet` has a [blanket
implementation](/docs/reference/glossary#blanket-implementation): it covers every type `T` that
implements `HasName`. For `Person`, one more implementation is left to write:

```rust
impl HasName for Person {
    fn name(&self) -> &str {
        &self.name
    }
}
```

`#[cgp_fn]` writes a trait and a blanket implementation like those of `Greet`, and
`#[derive(HasField)]` writes code like the last block. The real code is more general, and does the
same.

### What it costs to run

Both macros write ordinary traits and implementations. The compiler therefore finds the name by the
same rules as for any other trait, while it compiles the program. When the program runs, `greet`
gets a reference to the field, as `&self.name` would give it. This makes an implicit argument as
cheap as reading the field in a method of `Person`.

### One trait for every field

In the plain version, `Person` has to implement `HasName` before it can be greeted. Someone who
writes a struct would have to know the getter traits of every function that could use it.

CGP has one trait for all fields instead. It is also called `HasField`, and takes the name of the
field as a parameter. The derive implements it for each field of the struct, and `greet` asks for
the one with the name `name`. So `greet` and `Person` can come from two crates that do not know each
other, and a third crate can use them together. The [reference
page](/docs/reference/derives/derive_has_field) shows the code that the derive writes.

## Where to go next

- **Use CGP in an application:** [Swap a Storage Backend per
  Application](/docs/tutorials/storage-backend) gives one operation two implementations, and lets
  the program and its test choose.
- **Build the ideas from plain Rust:** the [area-calculation
  tutorials](/docs/tutorials/area-calculation) go on from functions like `greet` to traits with
  several implementations.
- **Read more on the arguments:** [Implicit arguments](/docs/concepts/implicit-arguments) explains
  when a field is borrowed, copied, or cloned.

---

*This page was drafted by the author and revised by an AI agent from the CGP knowledge base. Its
examples were verified by compiling them. See [How AI is used in this
project](/docs/ai/disclaimer#blog-posts-and-tutorials).*
