//! `docs/reference/handlers/combinators/index.md`, *Rules for the group*: `Calibrate` has no
//! promotion.

use cgp::prelude::*;

use cgp::extra::handler::{Computer, ComputerComponent, HandlerComponent, PipeHandlers};
use cgp_error_anyhow::UseAnyhowError;

#[cgp_computer]
pub async fn read_sensor(path: String) -> Result<String, anyhow::Error> {
    Ok(tokio::fs::read_to_string(path).await?)
}

#[cgp_computer]
pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
    Ok(text.trim().parse()?)
}

#[cgp_impl(new Calibrate)]
impl<Code> Computer<Code, f64> {
    type Output = f64;

    fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
        celsius + offset
    }
}

#[derive(HasField)]
pub struct Station {
    pub offset: f64,
}

delegate_components! {
    Station {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.HandlerComponent:
            PipeHandlers<Product![ReadSensor, ParseCelsius, Calibrate]>,
    }
}

check_components! {
    Station {
        HandlerComponent: ((), String),
    }
}

fn main() {}
