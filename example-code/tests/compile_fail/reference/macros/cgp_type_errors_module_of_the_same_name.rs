//! `docs/reference/abstract-types/cgp_type.md`, *Errors*: another item has the name of the
//! generated module.

use cgp::prelude::*;

pub mod scalar_type_provider {}

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

fn main() {}
