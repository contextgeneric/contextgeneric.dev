//! `docs/reference/handlers/components/cgp_computer.md`, *Forms*: the output has no name.

use cgp::prelude::*;

#[cgp_computer]
pub fn same(value: u8) -> impl Copy {
    value
}

fn main() {}
