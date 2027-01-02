//! `docs/reference/wiring/delegate_components.md`, *Errors*: `open` is an entry for the
//! component.

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}

#[cgp_impl(new ShowAny)]
impl<Value> Shower<Value> {
    fn show(&self, _value: Value) {}
}

pub struct App;

delegate_components! {
    App {
        open ShowerComponent;

        ShowerComponent: ShowAny,
    }
}

fn main() {}
