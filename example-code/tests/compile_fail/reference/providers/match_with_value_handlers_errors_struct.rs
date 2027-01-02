//! `docs/reference/handlers/dispatch/match_with_value_handlers.md`, *Errors*: the input is a
//! struct.

use cgp::prelude::*;

use cgp::extra::dispatch::MatchWithValueHandlers;
use cgp::extra::handler::ComputerComponent;

#[derive(CgpData)]
pub struct Window {
    pub width: f64,
}

#[cgp_computer]
pub fn show<Value: core::fmt::Display>(value: Value) -> String {
    value.to_string()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: MatchWithValueHandlers<Show>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), Window),
    }
}

fn main() {}
