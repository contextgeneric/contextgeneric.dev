//! `docs/reference/handlers/components/cgp_computer.md`, *Forms*: no argument names the `T`.

use cgp::prelude::*;

use core::str::FromStr;

#[cgp_computer]
pub fn parse<T: FromStr>(text: String) -> Option<T> {
    text.parse().ok()
}

fn main() {}
