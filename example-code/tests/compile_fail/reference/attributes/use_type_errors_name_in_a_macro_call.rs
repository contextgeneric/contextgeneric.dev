//! `docs/reference/abstract-types/use_type.md`, *Where the name works*: the name is not
//! replaced in the call of a macro.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_fn]
#[use_type(HasScalarType.Scalar)]
pub fn run(&self) -> Vec<Scalar>
where
    Scalar: Default,
 {
    vec![Scalar::default()]
}

fn main() {}
