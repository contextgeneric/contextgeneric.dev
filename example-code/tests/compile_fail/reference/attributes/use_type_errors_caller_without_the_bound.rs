//! `docs/reference/abstract-types/use_type.md`, *A type of another context*: a generic caller
//! repeats the bound.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[cgp_fn]
#[use_type(HasScalarType.Scalar in Types)]
pub fn run<Types>(&self, scalar: Scalar) {
    drop(scalar)
}

pub fn call<Context, Types>(_context: &Context)
where
    Context: Run<Types>,
{
}

fn main() {}
