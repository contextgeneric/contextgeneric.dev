//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Errors*: both derives write
//! `__PartialRefShape`.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum Shape {
    Circle(f64),
}

#[derive(CgpData)]
pub struct RefShape {
    pub radius: f64,
}

fn main() {}
