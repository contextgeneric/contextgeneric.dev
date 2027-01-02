//! `docs/reference/handlers/components/cgp_computer.md`, *Async functions*: an async step is no
//! `Computer`.

use cgp::prelude::*;

use cgp::extra::handler::ComputerComponent;

#[cgp_computer]
pub async fn same(value: u8) -> u8 {
    value
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: Same,
    }
}

check_components! {
    App {
        ComputerComponent: ((), u8),
    }
}

fn main() {}
