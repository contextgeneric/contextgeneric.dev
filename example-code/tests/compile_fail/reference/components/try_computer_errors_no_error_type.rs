//! `docs/reference/handlers/components/try_computer.md`, *Forms*: nothing binds the error type.

use cgp::prelude::*;

use cgp::extra::handler::TryComputerComponent;

#[cgp_computer]
pub fn double(value: u64) -> u64 {
    value * 2
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.TryComputerComponent: Double,
    }
}

check_components! {
    App {
        TryComputerComponent: ((), u64),
    }
}

fn main() {}
