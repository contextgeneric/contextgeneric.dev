//! `docs/reference/wiring/delegate_components.md`, *Refused forms*: a key from a module called
//! `open`.

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {}
}

pub mod open {
    pub use crate::GreeterComponent;
}

pub struct App;

delegate_components! {
    App {
        open::GreeterComponent: GreetHello,
    }
}

fn main() {}
