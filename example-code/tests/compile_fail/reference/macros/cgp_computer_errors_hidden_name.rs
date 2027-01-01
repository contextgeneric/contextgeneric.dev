//! `docs/reference/handlers/components/cgp_computer.md`, *Errors*: a parameter of the macro
//! hides the function.

use cgp::prelude::*;

#[cgp_computer]
pub fn arg_0(value: u8) -> u8 {
    value
}

fn main() {}
