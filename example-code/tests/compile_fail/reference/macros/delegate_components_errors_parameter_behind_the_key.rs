//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: the parameter of a key
//! stands in front of it.

use cgp::prelude::*;

#[cgp_type { name: ValueKey<Tag> }]
pub trait HasValueType<Tag> {
    type Value;
}

use value_type_provider::Value;

pub struct App;

delegate_components! {
    App {
        type Value<T> = Vec<T>;
    }
}

fn main() {}
