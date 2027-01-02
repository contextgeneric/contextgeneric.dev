//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Errors*: write the name of the
//! type.

use cgp::prelude::*;

#[derive(CgpData)]
pub struct Node {
    pub next: Option<Box<Self>>,
}

fn main() {}
