//! `docs/reference/wiring/use_delegate.md`, *Errors*: the trait has no `#[derive_delegate]`.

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
        ShowerComponent: UseDelegate<new ShowTable {
            u8: ShowAny,
        }>,
    }
}

check_components! {
    App {
        ShowerComponent: u8,
    }
}

fn main() {}
