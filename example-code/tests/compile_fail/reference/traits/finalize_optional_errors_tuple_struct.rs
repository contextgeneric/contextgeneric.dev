//! `docs/reference/extensible-data/optional-fields/finalize_optional.md`, *Errors*: a position
//! has no name for the error.

use cgp::prelude::*;

use cgp::extra::field::impls::{FinalizeOptional, HasOptionalBuilder};

#[derive(CgpData)]
pub struct Pair(pub u8, pub u8);

pub fn finish() {
    let _ = Pair::optional_builder().finalize_optional();
}

fn main() {}
