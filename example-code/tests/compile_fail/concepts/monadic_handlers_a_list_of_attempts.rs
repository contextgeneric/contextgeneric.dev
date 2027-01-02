//! *Monadic handlers*, under *A list of attempts*: an ordinary chain gives the whole `Result` to
//! the second function.

use cgp::prelude::*;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, String> {
    text.parse().map_err(|_| text)
}

#[cgp_computer]
pub fn parse_fahrenheit(text: String) -> Result<f64, String> {
    let degrees = text
        .strip_suffix('F')
        .and_then(|number| number.parse::<f64>().ok());

    match degrees {
        Some(degrees) => Ok((degrees - 32.0) / 1.8),
        None => Err(text),
    }
}

use cgp::extra::handler::{ComputerComponent, PipeHandlers};

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![ParseCelsius, ParseFahrenheit]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), String),
    }
}

fn main() {}
