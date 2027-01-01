//! `docs/reference/type-level/field.md`, *Forms*: the tag has to come from the expected type.

use cgp::prelude::*;

use cgp::core::field::types::Field;

pub fn build() {
    let field = Field::from(1u8);
}

fn main() {}
