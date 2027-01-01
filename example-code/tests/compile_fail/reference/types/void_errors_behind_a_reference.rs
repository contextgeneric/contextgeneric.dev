//! `docs/reference/type-level/void.md`, *Errors*: the last arm is missing.

use cgp::prelude::*;

use cgp::core::field::types::Either;
pub type Token = Sum![u32, bool];

pub fn weight_by_reference(token: &Token) -> u32 {
    match token {
        Either::Left(number) => *number,
        Either::Right(Either::Left(_)) => 1,
    }
}

fn main() {}
