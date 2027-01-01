//! `docs/reference/wiring/delegate_components.md`, *A provider for each type: `open`*: a
//! component with a prefix cannot be opened in a table that joins the namespace.

use cgp::prelude::*;

#[cgp_component(Shower)]
#[prefix(@app in DefaultNamespace)]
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
        namespace DefaultNamespace;
        open ShowerComponent;

        @ShowerComponent.u8: ShowAny,
    }
}

fn main() {}
