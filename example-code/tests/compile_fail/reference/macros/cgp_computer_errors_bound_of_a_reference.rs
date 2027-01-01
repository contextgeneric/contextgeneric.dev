//! `docs/reference/handlers/components/cgp_computer.md`, *The components that it serves*: a
//! `&u64` is no `Into<u64>`.

use cgp::prelude::*;

use cgp::extra::handler::ComputerRefComponent;

#[cgp_computer]
pub fn step<T: Into<u64>>(value: T) -> u64 {
    value.into()
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerRefComponent: Step,
    }
}

check_components! {
    App {
        ComputerRefComponent: ((), u64),
    }
}

fn main() {}
