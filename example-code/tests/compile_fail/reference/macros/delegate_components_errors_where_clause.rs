//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: the target takes no `where`
//! clause.

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub struct App<T>(pub T);

delegate_components! {
    <T> App<T>
    where
        T: Clone,
    {
        GreeterComponent: GreetHello,
    }
}

fn main() {}
