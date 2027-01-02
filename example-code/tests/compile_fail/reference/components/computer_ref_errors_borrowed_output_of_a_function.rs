//! `docs/reference/handlers/components/computer_ref.md`, *Forms*: one output has to serve every
//! lifetime.

use cgp::prelude::*;

use cgp::extra::handler::ComputerRefComponent;

#[cgp_computer]
pub fn same<'a>(text: &'a str) -> &'a str {
    text
}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerRefComponent: Same,
    }
}

check_components! {
    App {
        ComputerRefComponent: ((), str),
    }
}

fn main() {}
