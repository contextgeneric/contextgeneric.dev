//! `docs/reference/handlers/combinators/return_input.md`, *Forms*: the step would return a
//! borrow.

use cgp::prelude::*;

use cgp::extra::handler::{ComputerRefComponent, ReturnInput};

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerRefComponent: ReturnInput,
    }
}

check_components! {
    App {
        ComputerRefComponent: ((), str),
    }
}

fn main() {}
