//! `docs/reference/abstract-types/index.md`, *Rules for the group*: a field names the abstract
//! type, and the trait has `Send` as a supertrait.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType: Send {
    type Scalar;
}

#[derive(HasField)]
pub struct Window {
    pub width: <Window as HasScalarType>::Scalar,
    pub name: String,
}

delegate_components! {
    Window {
        type scalar_type_provider::Scalar = f64;
    }
}

fn main() {}
