//! `docs/reference/handlers/components/cgp_computer.md`, *Forms*: the generated call is not in
//! an `unsafe` block.

use cgp::prelude::*;

#[cgp_computer]
pub unsafe fn same(value: u8) -> u8 {
    value
}

fn main() {}
