//! `docs/reference/type-level/life.md`, *Forms*: `Life` is exact in its lifetime.

use cgp::prelude::*;

use cgp::core::field::types::Life;

pub fn shorten<'a>(life: Life<'static>, _text: &'a str) -> Life<'a> {
    life
}

fn main() {}
