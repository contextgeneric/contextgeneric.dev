//! `docs/reference/handlers/combinators/pipe_handlers.md`, *Errors*: an empty list is no
//! handler.

use cgp::prelude::*;

use cgp::extra::handler::{ComputerComponent, PipeHandlers};

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), f64),
    }
}

fn main() {}
