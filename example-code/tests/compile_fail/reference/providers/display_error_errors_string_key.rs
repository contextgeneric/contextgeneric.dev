use cgp::core::error::{ErrorRaiserComponent, error_type_provider};
use cgp::extra::error::DisplayError;
use cgp::prelude::*;

pub struct App;

delegate_components! {
    App {
        open ErrorRaiserComponent;
        type error_type_provider::Error = String;

        @ErrorRaiserComponent.String: DisplayError,
    }
}

check_components! {
    App {
        ErrorRaiserComponent: String,
    }
}

fn main() {}
