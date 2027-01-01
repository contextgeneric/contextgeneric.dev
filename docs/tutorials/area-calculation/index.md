---
title: 'Area calculation: from plain Rust functions to providers'
sidebar_label: 'Area Calculation Tutorial'
description: 'A Rust tutorial series that grows an area calculation from plain functions to context-generic functions, providers, and checked wiring.'
---

# Area Calculation Tutorial

The area of a rectangle takes one line of Rust. In a growing program, the code around such a line is
the harder part: something has to pass the width, and something has to say which types have an area.
This series shows on one small example how [Context-Generic Programming](/docs/) (CGP) does both.

We will build everything up from plain Rust functions, one step at a time. Each construct of CGP
comes in when the code before it has become inconvenient. By the end, rectangles and circles will
share one trait, each type will name its own implementation, and the compiler will check the choice.
You need basic Rust and some practice with traits, and no knowledge of CGP.

This page starts with plain Rust, and with two problems that the tutorials then solve.

## Plain functions

A function for the area of a rectangle takes the width and the height:

```rust
pub fn rectangle_area(width: f64, height: f64) -> f64 {
    width * height
}
```

Now suppose that some rectangles are drawn at a larger scale. A second function calls the first one,
and multiplies the area by the scale factor twice, once for each side:

```rust
pub fn scaled_rectangle_area(
    width: f64,
    height: f64,
    scale_factor: f64,
) -> f64 {
    rectangle_area(width, height) * scale_factor * scale_factor
}
```

The second function works only with `scale_factor`. It still has to take `width` and `height`,
because `rectangle_area` needs them. Two extra parameters are easy to bear. But real functions need
more values, and call each other through more layers. Each layer then has to pass on everything that
the layers below it need.

## Methods on a struct

In Rust, we usually put such values into a struct, and write methods for it:

```rust
pub struct Rectangle {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
}

impl Rectangle {
    pub fn rectangle_area(&self) -> f64 {
        self.width * self.height
    }

    pub fn scaled_rectangle_area(&self) -> f64 {
        self.rectangle_area() * self.scale_factor * self.scale_factor
    }
}
```

Both methods take only `&self` now, and `scaled_rectangle_area` no longer needs to know which fields
the other one reads. In return, both belong to this one struct. Programs grow, and so does the
struct. It may get a color, and a position in the plane:

```rust
pub struct ComplexRectangle {
    pub width: f64,
    pub height: f64,
    pub scale_factor: f64,
    pub color: Color,
    pub pos_x: f64,
    pub pos_y: f64,
}
```

Whoever wants only an area has to fill in all of these fields first. Another program may even need a
field that is not there, such as a `pos_z` for rectangles in space. Its author can ask for the new
field, which can break the code of everyone else who builds the struct. Otherwise, the author has to
copy the project and change the copy.

## What is missing

Plain functions make every caller pass the values on. Methods take the values from `self`, and tie
the code to one struct.

We would like to have both advantages: functions that take their values from `self`, on any struct
that has them. A type with a `width` and a `height` would then have an area, whatever else is in it.

## The three tutorials

1. **[Context-Generic Functions](/docs/tutorials/area-calculation/context-generic-functions)**
   writes `rectangle_area` once, for every struct with the two fields. The functions then call each
   other without passing anything on.
2. **[Static Dispatch](/docs/tutorials/area-calculation/static-dispatch)** adds circles, and one
   trait for the area of every shape. Rust rejects the first attempt, because of a rule called
   [coherence](/docs/reference/glossary#coherence). We then give each implementation a name, let
   each type choose one, and combine them.
3. **[Checking and Debugging](/docs/tutorials/area-calculation/checking)** makes a wrong choice on
   purpose. We find out where Rust reports it, and how to get the error to the line with the
   mistake.

---

*This page was drafted by the author and revised by an AI agent from the CGP knowledge base. Its
examples were verified by compiling them. See [How AI is used in this
project](/docs/ai/disclaimer#blog-posts-and-tutorials).*
