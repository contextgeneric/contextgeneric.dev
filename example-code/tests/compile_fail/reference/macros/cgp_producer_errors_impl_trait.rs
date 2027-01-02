//! `docs/reference/handlers/components/cgp_producer.md`, *Forms*: the output has no name.

use cgp::prelude::*;

#[cgp_producer]
pub fn one() -> impl Copy {
    1
}

fn main() {}
