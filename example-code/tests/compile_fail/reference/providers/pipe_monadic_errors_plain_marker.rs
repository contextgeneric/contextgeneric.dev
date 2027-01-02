//! `docs/reference/handlers/monads/pipe_monadic.md`, *Errors*: no second `Result` is in the
//! output.

use cgp::prelude::*;

use cgp::extra::handler::HandlerComponent;
use cgp::extra::monad::monadic::and_then::AndThenMonadic;
use cgp::extra::monad::providers::PipeMonadic;
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub async fn read_sensor(path: String) -> Result<String, anyhow::Error> {
    Ok(tokio::fs::read_to_string(path).await?)
}

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.HandlerComponent: PipeMonadic<AndThenMonadic, Product![ReadSensor, ParseCelsius]>,
    }
}

check_components! {
    App {
        HandlerComponent: ((), String),
    }
}

fn main() {}
