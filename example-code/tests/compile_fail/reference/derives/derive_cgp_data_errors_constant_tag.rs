//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Errors*: the generated methods
//! have a parameter of this name.

use cgp::prelude::*;

pub const _tag: u8 = 1;

#[derive(CgpData)]
pub struct Person {
    pub name: String,
}

fn main() {}
