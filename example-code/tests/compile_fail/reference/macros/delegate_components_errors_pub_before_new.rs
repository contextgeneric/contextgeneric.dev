//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: `new` stands without `pub`.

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
    pub new GreetingComponents {
        GreeterComponent: GreetHello,
    }
}

fn main() {}
