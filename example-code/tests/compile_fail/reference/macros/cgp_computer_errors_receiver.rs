//! `docs/reference/handlers/components/cgp_computer.md`, *Forms*: the function does not see the
//! context.

use cgp::prelude::*;

#[cgp_computer]
pub fn same(&self, value: u8) -> u8 {
    value
}

fn main() {}
