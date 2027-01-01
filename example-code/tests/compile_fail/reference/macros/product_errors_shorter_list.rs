//! `docs/reference/type-level/product.md`, *Errors*: the last entry is missing.

use cgp::prelude::*;

pub fn last(row: Product![u32, bool, u8]) -> u8 {
    row.1.1.0
}

pub fn last_of(row: Product![u32, bool]) -> u8 {
    last(row)
}

fn main() {}
