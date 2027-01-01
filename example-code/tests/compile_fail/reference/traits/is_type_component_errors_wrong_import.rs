//! `docs/reference/abstract-types/is_type_component.md`, *the top of the page*: the name of the
//! statement is another type.

use cgp::prelude::*;

use std::fmt::Error;

pub struct App;

delegate_components! {
    App {
        type Error = String;
    }
}

fn main() {}
