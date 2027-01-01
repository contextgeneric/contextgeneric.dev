//! `docs/reference/abstract-types/cgp_type.md`, *Errors*: the trait has one associated type and
//! nothing else.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;

    fn zero(&self) -> Self::Scalar;
}

fn main() {}
