//! `docs/reference/extensible-data/optional-fields/index.md`, *Rules for the group*:
//! `build_from` wants fields that are unset in the type.

use cgp::prelude::*;

use cgp::core::field::impls::CanBuildFrom;
use cgp::extra::field::impls::HasOptionalBuilder;

#[derive(CgpData)]
pub struct Login {
    pub host: String,
    pub user: String,
}

#[derive(CgpData)]
pub struct Host {
    pub host: String,
}

pub fn fill(host: Host) {
    Login::optional_builder().build_from(host);
}

fn main() {}
