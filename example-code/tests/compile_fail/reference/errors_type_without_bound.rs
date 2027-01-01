use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Copy;
}

pub struct App;

delegate_and_check_components! {
    App {
        type scalar_type_provider::Scalar = String;
    }
}

fn main() {}
