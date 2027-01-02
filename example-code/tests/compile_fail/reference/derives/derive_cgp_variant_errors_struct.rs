//! `docs/reference/extensible-data/shapes/derive_cgp_variant.md`, *Forms*: the derive is for an
//! enum.

use cgp::prelude::*;

#[derive(CgpVariant)]
pub struct Person {
    pub name: String,
}

fn main() {}
