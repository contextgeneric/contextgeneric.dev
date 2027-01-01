//! `docs/reference/handlers/components/cgp_computer.md`, *Errors*: the macro does not fill in
//! the lifetime.

use cgp::prelude::*;

#[cgp_computer]
pub fn first(text: &str) -> &str {
    text
}

fn main() {}
