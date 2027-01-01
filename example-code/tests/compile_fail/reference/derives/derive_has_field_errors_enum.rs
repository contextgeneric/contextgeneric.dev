//! `docs/reference/fields/derive_has_field.md`, *Forms*: the derive is for structs alone.

use cgp::prelude::*;

// error: expected `struct`
#[derive(HasField)]
pub enum Shape {
    Circle(f64),
}

fn main() {}
