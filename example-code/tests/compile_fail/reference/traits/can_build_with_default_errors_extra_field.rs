//! `docs/reference/extensible-data/optional-fields/can_build_with_default.md`, *Errors*: the
//! target has no `z`.

use cgp::prelude::*;

use cgp::extra::field::impls::CanBuildWithDefault;
#[derive(CgpData)]
pub struct Point2d {
    pub x: u64,
    pub y: u64,
}

#[derive(CgpData)]
pub struct Point3d {
    pub x: u64,
    pub y: u64,
    pub z: u64,
}

pub fn flatten(point: Point3d) -> Point2d {
    Point2d::build_with_default(point)
}

fn main() {}
