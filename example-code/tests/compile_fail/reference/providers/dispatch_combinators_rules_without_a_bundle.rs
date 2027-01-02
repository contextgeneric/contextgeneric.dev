//! `docs/reference/handlers/dispatch/index.md`, *Rules for the group*: a matcher is no
//! `TryComputer`.

use cgp::prelude::*;

use cgp::extra::dispatch::MatchWithValueHandlers;
use cgp::extra::handler::TryComputerComponent;
use cgp_error_anyhow::UseAnyhowError;

#[derive(CgpData)]
pub enum Reading {
    Temperature(f64),
    DewPoint(f64),
    Humidity(u8),
}

#[cgp_computer]
pub fn show<Value: core::fmt::Display>(value: Value) -> String {
    value.to_string()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.core.error: UseAnyhowError,
        @cgp.extra.handler.TryComputerComponent: MatchWithValueHandlers<Show>,
    }
}

check_components! {
    App {
        TryComputerComponent: ((), Reading),
    }
}

fn main() {}
