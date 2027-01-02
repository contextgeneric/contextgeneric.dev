//! `docs/reference/handlers/dispatch/handle_field_value.md`, *Errors*: `ShowTemperature` takes
//! an `f64`.

use cgp::prelude::*;

use cgp::extra::dispatch::{ExtractFieldAndHandle, MatchWithHandlers};

use cgp::extra::handler::ComputerComponent;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
}

#[cgp_computer]
pub fn show_temperature(celsius: f64) -> String {
    format!("{celsius:.1}°")
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithHandlers<Product![
            ExtractFieldAndHandle<Symbol!("Temperature"), ShowTemperature>,
        ]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), Reading),
    }
}

fn main() {}
