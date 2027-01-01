//! `docs/reference/wiring/delegate_components.md`, *Errors*: a table for a type of another
//! crate takes no path.

use cgp::prelude::*;

#[cgp_component(Shower)]
pub trait CanShow<Value> {
    fn show(&self, value: Value);
}

#[cgp_impl(new ShowAny)]
impl<Value> Shower<Value> {
    fn show(&self, _value: Value) {}
}

delegate_components! {
    String {
        open ShowerComponent;

        @ShowerComponent.u8: ShowAny,
    }
}

fn main() {}
