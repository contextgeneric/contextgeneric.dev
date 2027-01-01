//! `docs/reference/wiring/index.md`, *Rules for the group*: a table cannot have an entry for
//! every type and another one for a single type.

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

        @ShowerComponent.<Value> Value: ShowAny,
        @ShowerComponent.u8: ShowAny,
    }
}

fn main() {}
