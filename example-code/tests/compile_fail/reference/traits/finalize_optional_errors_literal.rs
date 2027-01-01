//! `docs/reference/extensible-data/optional-fields/finalize_optional.md`, *The error*: the
//! struct can get more fields later.

use cgp::prelude::*;

use cgp::extra::field::impls::MissingField;

pub fn missing_user() -> MissingField {
    MissingField { name: "user" }
}

fn main() {}
