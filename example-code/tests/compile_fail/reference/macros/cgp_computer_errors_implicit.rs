//! `docs/reference/handlers/components/cgp_computer.md`, *Forms*: the function does not see the
//! context.

use cgp::prelude::*;

#[cgp_computer]
pub fn correct(celsius: f64, #[implicit] offset: f64) -> f64 {
    celsius + offset
}

fn main() {}
