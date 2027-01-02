//! `docs/reference/handlers/dispatch/index.md`, *Rules for the group*: an open bug: the enum
//! has no variant.

use cgp::prelude::*;

use cgp::extra::dispatch::MatchWithValueHandlers;
use cgp::extra::handler::ComputerComponent;

#[derive(CgpData)]
pub enum Never {}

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
        ComputerComponent: ((), Never),
    }
}

fn main() {}
