//! `docs/reference/abstract-types/use_delegated_type.md`, *Forms*: a `#[cgp_type]` trait needs
//! the alias.

use cgp::prelude::*;

use cgp::core::types::UseDelegatedType;

#[cgp_type]
pub trait HasScalarType {
    type Scalar;
}

pub struct AppTypes;

delegate_components! {
    AppTypes {
        ScalarTypeProviderComponent: f64,
    }
}

pub struct App;

delegate_components! {
    App {
        ScalarTypeProviderComponent: UseDelegatedType<AppTypes>,
    }
}

check_components! {
    App {
        ScalarTypeProviderComponent,
    }
}

fn main() {}
