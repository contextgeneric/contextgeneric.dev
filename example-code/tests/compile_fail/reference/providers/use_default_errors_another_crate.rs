//! `docs/reference/wiring/use_default.md`, *Forms*: the impl is in another crate than the
//! component.

use cgp::prelude::*;

use cgp::core::component::UseDefault;
use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};

#[cgp_impl(UseDefault)]
#[use_type(HasErrorType.Error)]
impl ErrorRaiser<String> {
    fn raise_error(_error: String) -> Error {
        todo!()
    }
}

fn main() {}
