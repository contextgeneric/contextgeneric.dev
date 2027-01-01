---
title: 'Checking and debugging your wiring'
sidebar_label: 'Checking and Debugging'
sidebar_position: 3
description: 'Wiring is lazy, so a mis-wired context still compiles. Catch the mistake where you made it with check_components!, and read the error with cargo cgp check.'
---

# Checking and Debugging

In [Static Dispatch](/docs/tutorials/area-calculation/static-dispatch), each shape chose the
provider that calculates its area, and every choice was right. With [Context-Generic
Programming](/docs/) (CGP), the compiler also finds a wrong one. But it may report the mistake far
from the line that has it.

In this tutorial, we make such a mistake on purpose, and read its error three times: first as Rust
reports it on its own, then beside the wiring, and last in plain words.

## The program

We need only a part of the last tutorial's program. If you want the same line numbers as in the
errors below, replace your `src/main.rs` with this:

```rust title="src/main.rs"
use core::f64::consts::PI;

use cgp::prelude::*;

#[cgp_fn]
pub fn rectangle_area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
    width * height
}

#[cgp_fn]
pub fn circle_area(&self, #[implicit] radius: f64) -> f64 {
    PI * radius * radius
}

#[cgp_component(AreaCalculator)]
pub trait CanCalculateArea {
    fn area(&self) -> f64;
}

#[cgp_impl(new RectangleAreaCalculator)]
#[uses(RectangleArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.rectangle_area()
    }
}

#[cgp_impl(new CircleAreaCalculator)]
#[uses(CircleArea)]
impl AreaCalculator {
    fn area(&self) -> f64 {
        self.circle_area()
    }
}

#[derive(HasField)]
pub struct PlainCircle {
    pub radius: f64,
}
```

## A wrong choice

Here is the mistake. The circle gets the provider for rectangles:

```rust
delegate_components! {
    PlainCircle {
        AreaCalculatorComponent: RectangleAreaCalculator,
    }
}
```

This provider multiplies a width and a height, and a circle has neither. Add an empty `fn main() {}`
at the end, and run `cargo check`:

```text
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.65s
```

It compiles, without a warning. CGP wiring is **lazy**: an entry in the table only records which
provider the type uses. Rust looks at what the provider needs when something uses the trait, and
nothing does so yet.

## The error at the call

So let us ask the circle for its area:

```rust
fn main() {
    let circle = PlainCircle { radius: 2.0 };
    println!("{}", circle.area());
}
```

Now `cargo check` fails. The error has about forty lines, and starts like this:

```text
error[E0599]: the method `area` exists for struct `PlainCircle`, but its trait bounds were not satisfied
  --> src/main.rs:49:27
   |
37 | pub struct PlainCircle {
   | ---------------------- method `area` not found for this struct because it doesn't satisfy `PlainCircle: AreaCalculator<PlainCircle>` or `PlainCircle: CanCalculateArea`
...
49 |     println!("{}", circle.area());
   |                           ^^^^ this is an associated function, not a method
```

It says that `PlainCircle` cannot use the method. It mentions neither `width` nor `height`, and not
`RectangleAreaCalculator`, which is our mistake. It also points at the call in `main`. This line is
right, since asking a circle for its area makes sense. The wrong line is in the table above, and in
a real program it could be in another file.

## A check beside the table

Rust reports the mistake where the trait is used. So let us use it right beside the table, which
`check_components!` does. Put it between the table and `main`:

```rust
check_components! {
    PlainCircle {
        AreaCalculatorComponent,
    }
}
```

It states that `PlainCircle` can use this component, and `cargo check` reports that it cannot. Here
is the first error, shortened:

```text
error[E0277]: the trait bound `PlainCircle: CanUseComponent<AreaCalculatorComponent>` is not satisfied
  --> src/main.rs:49:9
   |
49 |         AreaCalculatorComponent,
   |         ^^^^^^^^^^^^^^^^^^^^^^^ unsatisfied trait bound
   |
help: the trait `HasField<Symbol<5, Chars<'w', Chars<'i', Chars<_, Chars<'t', Chars<'h', Nil>>>>>>>` is not implemented for `PlainCircle`
...
note: required for `PlainCircle` to implement `RectangleArea`
...
note: required for `RectangleAreaCalculator` to implement `IsProviderFor<AreaCalculatorComponent, PlainCircle>`
```

This is much better. The error points at the check, right below the wrong line. Its notes name
`RectangleAreaCalculator`, and the function `RectangleArea` that it uses.

The cause is there too, in the line that starts with `help`. CGP writes the name of a field as a
type, letter by letter, and this one spells `width`. The compiler even leaves out a letter that the
name shares with `radius`. The error at the call follows below, unchanged.

## The error in plain words

CGP has a tool that reads such types for you. Install it once:

```bash
cargo install --locked cargo-cgp
cargo cgp setup
```

The [installation page](/docs/tooling/cargo-cgp/installation) has other ways, and says what `setup`
does. Then run `cargo cgp check` in place of `cargo check`. For the same program, it prints one
error:

```text
error[E0277]: [CGP-E001] missing fields `width` and `height` on `PlainCircle`
  --> src/main.rs:49:9
   |
49 |         AreaCalculatorComponent,
   |         ^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: root causes:
             - [CGP-E110] missing field `width` on `PlainCircle`
             - [CGP-E110] missing field `height` on `PlainCircle`
           this is required through the dependency chain:
             [CGP-E101] consumer trait impl `CanCalculateArea` for context `PlainCircle`
             └─ [CGP-E102] provider trait impl `AreaCalculator` with context `PlainCircle` for provider `RectangleAreaCalculator`
               └─ [CGP-E104] trait impl `RectangleArea` for `PlainCircle`
                 ├─ [CGP-E104] trait impl `ValueGetter<PlainCircle, Symbol!("width")>` for `CopyField`
                 │ └─ [CGP-E104] trait impl `FieldGetter<PlainCircle, Symbol!("width")>` for `UseContext`
                 │   └─ [CGP-E110] missing field `width` on `PlainCircle`
                 └─ [CGP-E104] trait impl `ValueGetter<PlainCircle, Symbol!("height")>` for `CopyField`
                   └─ [CGP-E104] trait impl `FieldGetter<PlainCircle, Symbol!("height")>` for `UseContext`
                     └─ [CGP-E110] missing field `height` on `PlainCircle`
   = help: add the fields `width` and `height` to `PlainCircle`
```

The first line has the answer: the circle lacks a `width` and a `height`. The tree below it shows
who asked for them. It leads from the trait through `RectangleAreaCalculator` to `RectangleArea`,
and ends at the two fields. The lines between are the steps in which CGP reads a field.

The `help` suggests adding the fields. That would compile, but a circle has no width. The tree shows
the better repair, since it names the provider that does not belong there.

`cargo cgp check` leads with the root cause for the classes it recognizes. It passes on any other
error as the compiler wrote it.

## The repair

The circle needs the other provider:

```rust
delegate_components! {
    PlainCircle {
        AreaCalculatorComponent: CircleAreaCalculator,
    }
}

check_components! {
    PlainCircle {
        AreaCalculatorComponent,
    }
}
```

The program now compiles and runs:

```text
$ cargo run -q
12.566370614359172
```

Leave the check in the code. It adds nothing to the running program, and the next wrong entry in
this table will be reported right there. Write one for each type that you wire.

## How it works

*This part is optional. It shows what `check_components!` stands for.*

In plain Rust, we could write the check as a trait with a bound, and an empty implementation:

```rust
pub trait CanUseAreaCalculator: CanCalculateArea {}

impl CanUseAreaCalculator for PlainCircle {}
```

Nobody calls this trait. But Rust accepts the implementation only if `PlainCircle` has a
`CanCalculateArea`, so it has to look at the table here. `check_components!` writes such an
implementation for each component in its list.

The bound of the macro is called `CanUseComponent`, and the notes of the error also mention
`IsProviderFor`. CGP generates both, and you write neither. [Checking your
wiring](/docs/concepts/check-traits#the-isproviderfor-marker) explains how they let the compiler
name the missing field.

## Where to go next

- **Wire an application:** [Swap a Storage Backend per Application](/docs/tutorials/storage-backend)
  gives a program and its test a storage backend each, and checks both tables.
- **Check other tables:** the [reference on checking](/docs/reference/checking) has the forms for
  components with type parameters, and for a provider inside another.
- **Look up an error:** [Compile errors](/docs/reference/errors) lists the common ones with their
  causes.

---

*This page was written by an AI agent from the CGP knowledge base. Its code and every diagnostic it
quotes were produced by compiling and running the program. See
[How AI is used in this project](/docs/ai/disclaimer#documentation-and-reference-pages).*
