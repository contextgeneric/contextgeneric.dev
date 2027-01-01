//! `docs/reference/extensible-data/casts/can_build_from.md`, *Errors*: a marker has no `name`.

use cgp::prelude::*;

use cgp::core::field::impls::CanBuildFrom;

use cgp::core::field::traits::HasBuilder;

#[derive(CgpData)]
pub struct Marker {
    pub x: f64,
    pub y: f64,
    pub text: String,
}

#[derive(CgpData)]
pub struct Label {
    pub name: String,
}

pub fn fill(label: Label) {
    Marker::builder().build_from(label);
}

fn main() {}
