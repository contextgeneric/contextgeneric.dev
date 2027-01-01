//! `docs/reference/extensible-data/casts/can_build_from.md`, *Errors*: both labels have a text.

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
    pub text: String,
}

pub fn fill(label: Label, other: Label) {
    Marker::builder().build_from(label).build_from(other);
}

fn main() {}
