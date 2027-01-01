//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Errors*: leave out the default.

use cgp::prelude::*;

#[derive(CgpData)]
pub struct Page<T = u32> {
    pub items: Vec<T>,
}

fn main() {}
