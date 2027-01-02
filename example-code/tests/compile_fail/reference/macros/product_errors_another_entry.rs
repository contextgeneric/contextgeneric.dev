//! `docs/reference/type-level/product.md`, *Errors*: the second entry has another type.

use cgp::prelude::*;

pub fn last(row: Product![u32, bool, u8]) -> u8 {
    row.1.1.0
}

pub fn last_of(row: Product![u32, u8, u8]) -> u8 {
    last(row)
}

fn main() {}
