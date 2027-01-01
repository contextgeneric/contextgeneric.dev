//! `docs/reference/type-level/field.md`, *Forms*: two tags are two types.

use cgp::prelude::*;

use cgp::core::field::types::Field;

pub fn compare(a: Field<Symbol!("a"), u8>, b: Field<Symbol!("b"), u8>) -> bool {
    a == b
}

fn main() {}
