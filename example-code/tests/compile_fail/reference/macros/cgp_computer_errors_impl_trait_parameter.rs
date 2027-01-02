//! `docs/reference/handlers/components/cgp_computer.md`, *Forms*: the input has no name.

use cgp::prelude::*;

#[cgp_computer]
pub fn show(value: impl ToString) -> String {
    value.to_string()
}

fn main() {}
