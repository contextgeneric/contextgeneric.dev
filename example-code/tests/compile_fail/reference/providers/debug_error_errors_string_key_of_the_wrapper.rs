use cgp::core::error::{ErrorWrapperComponent, error_type_provider};
use cgp::extra::error::DebugError;
use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        open ErrorWrapperComponent;
        type error_type_provider::Error = String;

        @ErrorWrapperComponent.String: DebugError,
    }
}

check_components! {
    App {
        ErrorWrapperComponent: String,
    }
}

fn main() {}
