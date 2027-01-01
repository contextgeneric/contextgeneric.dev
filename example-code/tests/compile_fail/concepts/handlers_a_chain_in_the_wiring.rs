//! *Handlers*, under *A chain in the wiring*: two steps of the chain are swapped.

use cgp::prelude::*;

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

use cgp::extra::handler::{PipeHandlers, TryComputerComponent};
use cgp_error_anyhow::UseAnyhowError;

pub struct FahrenheitApp;

delegate_components! {
    FahrenheitApp {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent:
            PipeHandlers<Product![ParseCelsius, ShowDegrees, ToFahrenheit]>,
    }
}

check_components! {
    FahrenheitApp {
        TryComputerComponent: ((), String),
    }
}

fn main() {}
