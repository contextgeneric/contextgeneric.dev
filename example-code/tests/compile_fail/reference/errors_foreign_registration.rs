use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
use cgp::prelude::*;

#[cgp_impl(new RaiseByPanic)]
#[default_impl(@cgp.core.error.raiser.ErrorRaiserComponent.String in DefaultNamespace)]
#[use_type(HasErrorType.Error)]
impl ErrorRaiser<String> {
    fn raise_error(error: String) -> Error {
        panic!("{error}")
    }
}

fn main() {}
