//! `docs/reference/extensible-data/shapes/derive_from_variant.md`, *Forms*: the derive is for
//! an enum.

use cgp::prelude::*;

#[derive(FromVariant)]
pub struct Person {
    pub name: String,
}

fn main() {}
