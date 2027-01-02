//! `docs/reference/wiring/delegate_components.md`, *Errors*: the namespace has a route for the
//! error type already.

use cgp::prelude::*;

use cgp::core::error::error_type_provider::Error;

pub struct App;

delegate_components! {
    App {
        namespace DefaultNamespace;
        type Error = String;
    }
}

fn main() {}
