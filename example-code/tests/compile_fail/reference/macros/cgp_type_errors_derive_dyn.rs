//! `docs/reference/abstract-types/cgp_type.md`, *Other attributes*: the trait has no method, so
//! `#[derive_dyn]` is refused.

use cgp::prelude::*;

#[cgp_type]
#[derive_dyn]
pub trait HasScalarType {
    type Scalar;
}

fn main() {}
