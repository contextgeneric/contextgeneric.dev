//! `docs/reference/handlers/components/cgp_computer.md`, *The components that it serves*: the
//! input is a tuple of references.

use cgp::prelude::*;

use cgp::extra::handler::ComputerRefComponent;

#[cgp_computer]
pub fn step(a: &u64, b: &u64) -> u64 {
    a + b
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
        ComputerRefComponent: ((), (u64, u64)),
    }
}

fn main() {}
