//! `docs/reference/wiring/delegate_components.md`, *Errors*: the key is the trait in place of
//! its component.

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App;

delegate_components! {
    App {
        CanGreet: GreetHello,
    }
}

fn main() {}
