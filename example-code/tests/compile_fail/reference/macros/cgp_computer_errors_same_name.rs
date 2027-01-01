//! `docs/reference/handlers/components/cgp_computer.md`, *Forms*: the macro declares a `Circle`
//! too.

use cgp::prelude::*;

pub struct Circle(pub f64);

#[cgp_computer]
pub fn circle(radius: f64) -> Circle {
    Circle(radius)
}

fn main() {}
