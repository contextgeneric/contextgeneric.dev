//! `docs/reference/handlers/dispatch/index.md`, *Rules for the group*: two arms take
//! `Temperature`.

use cgp::prelude::*;

use cgp::extra::dispatch::{ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers};

use cgp::extra::handler::ComputerComponent;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
    DewPoint(f64),
    Humidity(u8),
}

#[cgp_computer]
pub fn show_temperature(celsius: f64) -> String {
    format!("{celsius:.1}°")
}

#[cgp_computer]
pub fn show_dew_point(celsius: f64) -> String {
    format!("dew at {celsius:.1}°")
}

#[cgp_computer]
pub fn show_humidity(percent: u8) -> String {
    format!("{percent} %")
}

pub type On<Name, Handler> = ExtractFieldAndHandle<Name, HandleFieldValue<Handler>>;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithHandlers<Product![
            On<Symbol!("Temperature"), ShowTemperature>,
            On<Symbol!("Temperature"), ShowTemperature>,
            On<Symbol!("DewPoint"), ShowDewPoint>,
            On<Symbol!("Humidity"), ShowHumidity>,
        ]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), Reading),
    }
}

fn main() {}
