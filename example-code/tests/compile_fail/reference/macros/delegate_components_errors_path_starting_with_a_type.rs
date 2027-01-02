//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: the path of a `type`
//! statement does not start with a type that is no key.

use cgp::prelude::*;

#[cgp_type]
pub trait HasWidthType {
    type Width;
}

use width_type_provider::Width;

pub struct App;

delegate_components! {
    App {
        type @App.Width = u32;
    }
}

fn main() {}
