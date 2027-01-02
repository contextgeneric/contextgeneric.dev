//! `docs/reference/handlers/components/cgp_producer.md`, *Forms*: a producer has no input.

use cgp::prelude::*;

#[cgp_producer]
pub fn same(value: u8) -> u8 {
    value
}

fn main() {}
