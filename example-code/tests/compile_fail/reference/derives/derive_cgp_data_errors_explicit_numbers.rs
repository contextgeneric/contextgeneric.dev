//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Errors*: the numbers stay on
//! the partial type.

use cgp::prelude::*;

#[derive(CgpData)]
pub enum Code {
    A = 1,
    B = 2,
}

fn main() {}
