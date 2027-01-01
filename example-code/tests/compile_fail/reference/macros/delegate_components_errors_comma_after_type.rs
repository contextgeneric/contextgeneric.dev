//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: a `type` statement ends
//! with a semicolon.

use cgp::prelude::*;

#[cgp_type]
pub trait HasWidthType {
    type Width;
}

use width_type_provider::Width;

pub struct App;

delegate_components! {
    App {
        type Width = u32,
    }
}

fn main() {}
