//! `docs/reference/handlers/combinators/pipe_handlers.md`, *Errors*: `ToFahrenheit` gets the
//! whole `Result`.

use cgp::prelude::*;

use cgp::extra::handler::{ComputerComponent, PipeHandlers};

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

        @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![ParseCelsius, ToFahrenheit, ShowDegrees]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), String),
    }
}

fn main() {}
