//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: a call has one target.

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

pub struct Other;

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }

    Other {
        GreeterComponent: GreetHello,
    }
}

fn main() {}
