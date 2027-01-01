//! `docs/reference/extensible-data/casts/can_build_from.md`, *Errors*: the label has no list of
//! its fields.

use cgp::prelude::*;

use cgp::core::field::impls::CanBuildFrom;

use cgp::core::field::traits::HasBuilder;

#[derive(CgpData)]
pub struct Marker {
    pub x: f64,
    pub y: f64,
    pub text: String,
}

#[derive(BuildField)]
pub struct Label {
    pub text: String,
}

pub fn fill(label: Label) {
    Marker::builder().build_from(label);
}

fn main() {}
