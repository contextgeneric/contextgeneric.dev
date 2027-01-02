//! `docs/reference/extensible-data/shapes/derive_has_fields.md`, *Errors*: a union has no list
//! of fields.

use cgp::prelude::*;

#[derive(HasFields)]
pub union Bits {
    pub word: u32,
    pub half: u16,
}

fn main() {}
