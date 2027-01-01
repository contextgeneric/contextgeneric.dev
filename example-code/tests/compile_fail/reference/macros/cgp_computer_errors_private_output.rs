//! `docs/reference/handlers/components/cgp_computer.md`, *Forms*: the provider is `pub`.

use cgp::prelude::*;

struct Circle(f64);

#[cgp_computer]
fn make_circle(radius: f64) -> Circle {
    Circle(radius)
}

fn main() {}
