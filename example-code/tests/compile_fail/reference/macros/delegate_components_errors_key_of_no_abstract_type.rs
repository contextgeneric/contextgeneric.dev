//! `docs/reference/wiring/delegate_components.md`, *An abstract type: `type`*: a key that is
//! not one of an abstract type.

use cgp::prelude::*;

use std::fmt::Error;

pub struct App;

delegate_components! {
    App {
        type Error = String;
    }
}

fn main() {}
