//! `docs/reference/abstract-types/use_type.md`, *Where it stands*: a trait takes no import with
//! `open`.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_component(Reporter)]
#[use_type(HasScalarType.{open Scalar})]
pub trait CanReport {
    fn report(&self, scalar: Scalar);
}

fn main() {}
