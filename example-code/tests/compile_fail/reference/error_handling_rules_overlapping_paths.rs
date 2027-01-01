use cgp::core::error::ErrorRaiserComponent;
use cgp::prelude::*;
use cgp_error_anyhow::{DisplayAnyhowError, UseAnyhowError};

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.core.error.raiser.ErrorRaiserComponent.String: DisplayAnyhowError,
    }
}

fn main() {}
