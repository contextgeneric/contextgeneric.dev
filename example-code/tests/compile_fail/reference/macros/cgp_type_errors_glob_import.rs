//! `docs/reference/abstract-types/cgp_type.md`, *Errors*: a glob import brings in a trait of
//! the same name.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

pub mod inner {
    use super::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }
}

fn main() {}
