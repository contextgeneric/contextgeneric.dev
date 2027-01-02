//! `docs/reference/handlers/components/cgp_producer.md`, *Errors*: a parameter of the macro
//! hides the function.

use cgp::prelude::*;

#[cgp_producer]
pub fn _code() -> u8 {
    1
}

fn main() {}
