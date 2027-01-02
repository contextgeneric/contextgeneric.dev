//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Forms*: a payload struct has to
//! take the named fields.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum Shape {
    Rect { width: f64 },
}

fn main() {}
