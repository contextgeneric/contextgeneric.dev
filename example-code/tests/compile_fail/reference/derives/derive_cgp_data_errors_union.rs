//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Forms*: the derive takes a
//! struct or an enum.

use cgp::prelude::*;

#[derive(CgpData)]
pub union Bits {
    pub word: u32,
    pub half: u16,
}

fn main() {}
