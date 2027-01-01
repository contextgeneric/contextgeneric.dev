//! `docs/reference/extensible-data/shapes/derive_cgp_record.md`, *Forms*: the derive is for a
//! struct.

use cgp::prelude::*;

#[derive(CgpRecord)]
pub enum Shape {
    Circle(f64),
}

fn main() {}
