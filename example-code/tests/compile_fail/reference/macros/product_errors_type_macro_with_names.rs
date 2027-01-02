//! `docs/reference/type-level/product.md`, *Errors*: the macro gives a type.

use cgp::prelude::*;

pub fn row(x: u8, y: u8) {
    let row = Product![x, y];
}

fn main() {}
