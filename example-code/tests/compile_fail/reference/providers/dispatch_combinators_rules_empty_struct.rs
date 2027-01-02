//! `docs/reference/handlers/dispatch/index.md`, *Rules for the group*: an open bug: the struct
//! has no field.

use cgp::prelude::*;

use cgp::extra::dispatch::BuildWithHandlers;
use cgp::extra::handler::ComputerComponent;

#[derive(CgpData)]
pub struct Empty {}

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;

        @cgp.extra.handler.ComputerComponent: BuildWithHandlers<Empty, Product![]>,
    }
}

check_components! {
    App {
        ComputerComponent: ((), ()),
    }
}

fn main() {}
