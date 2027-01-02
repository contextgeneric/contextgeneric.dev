//! `docs/reference/extensible-data/index.md`, *Rules for the group*: the name matches, and the
//! type does not.

use cgp::prelude::*;

use cgp::core::field::impls::CanBuildFrom;
use cgp::core::field::traits::HasBuilder;

#[derive(CgpData)]
pub struct Source {
    pub count: u32,
}

#[derive(CgpData)]
pub struct Target {
    pub count: u64,
}

pub fn fill(source: Source) {
    Target::builder().build_from(source);
}

fn main() {}
