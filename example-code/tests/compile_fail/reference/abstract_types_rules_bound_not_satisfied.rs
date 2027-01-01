//! `docs/reference/abstract-types/index.md`, *Rules for the group*: a check finds a type that
//! misses a bound.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Copy;
}

pub struct App;

delegate_components! {
    App {
        type scalar_type_provider::Scalar = String;
    }
}

check_components! {
    App {
        ScalarTypeProviderComponent,
    }
}

fn main() {}
