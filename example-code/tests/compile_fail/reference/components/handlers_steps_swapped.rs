//! `docs/reference/handlers/index.md`, *Rules for the group*: the text is no number.

use cgp::prelude::*;

use cgp::extra::handler::{PipeHandlers, TryComputerComponent};
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

#[cgp_computer]
pub fn to_fahrenheit(celsius: f64) -> f64 {
    celsius * 1.8 + 32.0
}

#[cgp_computer]
pub fn show_degrees(degrees: f64) -> String {
    format!("{degrees:.1}°")
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeHandlers<Product![ParseCelsius, ShowDegrees, ToFahrenheit]>,
    }
}

check_components! {
    App {
        TryComputerComponent: ((), String),
    }
}

fn main() {}
