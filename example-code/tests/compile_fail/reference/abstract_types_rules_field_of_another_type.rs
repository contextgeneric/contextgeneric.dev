//! `docs/reference/abstract-types/index.md`, *Rules for the group*: the fields have to fit the
//! chosen type.

use cgp::prelude::*;

#[cgp_type]
pub trait HasScalarType {
    type Scalar: Copy;
}

#[cgp_fn]
#[use_type(HasScalarType.Scalar)]
pub fn run(&self, #[implicit] width: Scalar) -> Scalar {
    width
}

#[derive(HasField)]
pub struct Window {
    pub width: f64,
    pub height: f64,
}

delegate_components! {
    Window {
        type scalar_type_provider::Scalar = f32;
    }
}

pub fn call(window: &Window) {
    window.run();
}

fn main() {}
