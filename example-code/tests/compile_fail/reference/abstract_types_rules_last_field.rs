//! `docs/reference/abstract-types/index.md`, *Rules for the group*: the last field names the
//! abstract type of its own struct.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

#[derive(HasField)]
pub struct Window {
    pub name: String,
    pub width: <Window as HasScalarType>::Scalar,
}

delegate_components! {
    Window {
        type scalar_type_provider::Scalar = f64;
    }
}

fn main() {}
