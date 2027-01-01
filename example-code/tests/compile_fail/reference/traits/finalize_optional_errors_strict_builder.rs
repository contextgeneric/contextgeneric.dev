//! `docs/reference/extensible-data/optional-fields/finalize_optional.md`, *Errors*: the type
//! says already what is set.

use cgp::prelude::*;

use cgp::core::field::traits::HasBuilder;
use cgp::extra::field::impls::FinalizeOptional;

#[derive(CgpData)]
pub struct Login {
    pub host: String,
    pub user: String,
}

pub fn finish() {
    let _ = Login::builder().finalize_optional();
}

fn main() {}
