//! `docs/reference/handlers/components/cgp_computer.md`, *Formal grammar*: a type cannot be
//! called `2d`.

use cgp::prelude::*;

#[cgp_computer]
pub fn _2d(value: u8) -> u8 {
    value
}

fn main() {}
