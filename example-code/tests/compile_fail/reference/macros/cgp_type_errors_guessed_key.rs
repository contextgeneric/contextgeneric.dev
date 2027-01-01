//! `docs/reference/abstract-types/cgp_type.md`, *Errors*: the key is named after the type, and
//! not after the trait.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

pub struct App;

delegate_components! {
    App {
        HasScalarTypeComponent: UseType<f64>,
    }
}

fn main() {}
