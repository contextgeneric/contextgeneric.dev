//! `docs/reference/type-level/void.md`, *the opening*: a new type in the sum stops the match
//! from compiling.

use cgp::prelude::*;

use cgp::core::field::types::Either;
pub type Token = Sum![u32, bool, String];

pub fn weight(token: Token) -> u32 {
    match token {
        Either::Left(number) => number,
        Either::Right(Either::Left(_)) => 1,
    }
}

fn main() {}
