//! `docs/reference/extensible-data/shapes/derive_has_fields.md`, *Errors*: each entry of the
//! list needs a size.

use cgp::prelude::*;

#[derive(HasFields)]
pub struct Packet {
    pub id: u8,
    pub body: [u8],
}

fn main() {}
