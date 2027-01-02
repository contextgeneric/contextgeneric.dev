//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: a path starts with `@`,
//! also in a `type` statement.

use cgp::prelude::*;

#[cgp_type]
pub trait HasWidthType {
    type Width;
}

use width_type_provider::Width;

pub struct App;

delegate_components! {
    App {
        type app.Width = u32;
    }
}

fn main() {}
