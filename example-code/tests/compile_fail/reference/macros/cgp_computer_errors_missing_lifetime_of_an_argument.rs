//! `docs/reference/handlers/components/cgp_computer.md`, *Errors*: the macro does not fill in
//! the lifetime.

use cgp::prelude::*;

use std::borrow::Cow;

#[cgp_computer]
pub fn length(text: Cow<str>) -> usize {
    text.len()
}

fn main() {}
