//! `docs/reference/handlers/combinators/pipe_handlers.md`, *A borrowed input*: `PromoteRef` is
//! missing.

use cgp::prelude::*;

use cgp::extra::handler::{ComputerRefComponent, PipeHandlers};

#[cgp_computer]
pub fn mean(readings: &[f64]) -> f64 {
    readings.iter().sum::<f64>() / readings.len() as f64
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

        @cgp.extra.handler.ComputerRefComponent: PipeHandlers<Product![Mean, ShowDegrees]>,
    }
}

check_components! {
    App {
        ComputerRefComponent: ((), [f64]),
    }
}

fn main() {}
