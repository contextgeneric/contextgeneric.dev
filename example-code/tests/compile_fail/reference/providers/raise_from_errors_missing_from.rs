use std::io;

use cgp::core::error::{ErrorRaiserComponent, error_type_provider};
use cgp::extra::error::RaiseFrom;
use cgp::prelude::*;

#[derive(Debug)]
pub enum AppError {
    Offline,
}

pub struct App;

delegate_components! {
    App {
        type error_type_provider::Error = AppError;
        ErrorRaiserComponent: RaiseFrom,
    }
}

check_components! {
    App {
        ErrorRaiserComponent: io::Error,
    }
}

fn main() {}
