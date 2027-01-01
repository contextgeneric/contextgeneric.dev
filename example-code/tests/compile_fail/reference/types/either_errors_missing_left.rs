//! `docs/reference/type-level/either.md`, *Errors*: the second alternative needs a `Left` as
//! well.

use cgp::prelude::*;

use cgp::core::field::types::Either;

pub fn flag() -> Sum![u32, bool] {
    Either::Right(true)
}

fn main() {}
