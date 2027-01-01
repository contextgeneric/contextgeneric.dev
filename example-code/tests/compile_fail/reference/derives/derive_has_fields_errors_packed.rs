//! `docs/reference/extensible-data/shapes/derive_has_fields.md`, *Errors*: Rust allows no
//! reference to the second field.

use cgp::prelude::*;

#[derive(HasFields)]
#[repr(packed)]
pub struct Header {
    pub kind: u8,
    pub length: u32,
}

fn main() {}
