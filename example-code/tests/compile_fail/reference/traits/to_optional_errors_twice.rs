//! `docs/reference/extensible-data/optional-fields/to_optional.md`, *Errors*: each field is
//! optional already.

use cgp::prelude::*;

use cgp::extra::field::impls::{HasOptionalBuilder, ToOptional};

#[derive(CgpData)]
pub struct Login {
    pub host: String,
    pub user: String,
}

pub fn relax_again() {
    Login::optional_builder().to_optional();
}

fn main() {}
