//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: an associated type is no
//! key.

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub trait HasKey {
    type Key;
}

pub struct Foo;

impl HasKey for Foo {
    type Key = GreeterComponent;
}

pub struct App;

delegate_components! {
    App {
        <Foo as HasKey>::Key: GreetHello,
    }
}

fn main() {}
