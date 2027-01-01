//! `docs/reference/handlers/monads/pipe_monadic.md`, *Errors*: the last step returns no
//! `Result`.

use cgp::prelude::*;

use cgp::extra::handler::ComputerComponent;
use cgp::extra::monad::monadic::and_then::AndThenMonadic;
use cgp::extra::monad::providers::PipeMonadic;

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, String> {
    text.parse().map_err(|_| text)
}

#[cgp_computer]
pub fn show_temperature(celsius: f64) -> String {
    format!("{celsius:.1}°")
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: PipeMonadic<AndThenMonadic, Product![ParseCelsius, ShowTemperature]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), String),
    }
}

fn main() {}
