//! `docs/reference/extensible-data/shapes/derive_build_field.md`, *Forms*: the derive is for a
//! struct.

use cgp::prelude::*;

#[derive(BuildField)]
pub enum Shape {
    Circle(f64),
}

fn main() {}
