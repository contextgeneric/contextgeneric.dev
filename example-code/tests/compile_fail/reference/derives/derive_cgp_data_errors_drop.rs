//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Errors*: Rust lets no field
//! move out of such a type.

use cgp::prelude::*;

#[derive(CgpData)]
pub struct Session {
    pub token: String,
}

impl Drop for Session {
    fn drop(&mut self) {}
}

fn main() {}
