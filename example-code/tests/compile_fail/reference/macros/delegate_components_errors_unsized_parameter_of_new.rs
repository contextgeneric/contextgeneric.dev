//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: an open bug: a table with
//! `new` takes no unsized parameter.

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
    <T: ?Sized> new BoxComponents<T> {
        GreeterComponent: GreetHello,
    }
}

fn main() {}
