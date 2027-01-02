//! `docs/reference/wiring/delegate_components.md`, *Operators*: `->` asks at once whether the
//! table has the key.

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

delegate_components! {
    new EmptyComponents {}
}

pub struct App;

delegate_components! {
    App {
        GreeterComponent -> EmptyComponents,
    }
}

fn main() {}
