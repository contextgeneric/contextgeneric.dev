//! `docs/reference/handlers/combinators/use_input_delegate.md`, *Forms*: the table has no entry
//! for `bool`.

use cgp::prelude::*;

use cgp::extra::handler::{ComputerComponent, UseInputDelegate};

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
        ComputerComponent: UseInputDelegate<new DisplayTable {
            f64: ShowDegrees,
        }>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), bool),
    }
}

fn main() {}
