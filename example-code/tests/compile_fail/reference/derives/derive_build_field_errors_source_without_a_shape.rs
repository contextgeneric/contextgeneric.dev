//! `docs/reference/extensible-data/shapes/derive_build_field.md`, *Forms*: the source of
//! `build_from` needs `HasFields`.

use cgp::prelude::*;

use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::HasBuilder;

#[derive(BuildField)]
pub struct Source {
    pub name: String,
}

#[derive(BuildField)]
pub struct Target {
    pub name: String,
    pub age: u8,
}

pub fn fill(source: Source) {
    Target::builder().build_from(source);
}

fn main() {}
