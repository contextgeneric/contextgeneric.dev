//! `docs/reference/handlers/components/cgp_producer.md`, *Forms*: a producer is synchronous.

use cgp::prelude::*;

#[cgp_producer]
pub async fn one() -> u8 {
    1
}

fn main() {}
