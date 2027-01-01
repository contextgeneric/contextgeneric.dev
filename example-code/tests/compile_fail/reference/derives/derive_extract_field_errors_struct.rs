//! `docs/reference/extensible-data/shapes/derive_extract_field.md`, *Forms*: the derive is for
//! an enum.

use cgp::prelude::*;

#[derive(ExtractField)]
pub struct Person {
    pub name: String,
}

fn main() {}
