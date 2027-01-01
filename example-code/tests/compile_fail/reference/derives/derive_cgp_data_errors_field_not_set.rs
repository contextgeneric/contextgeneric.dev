//! `docs/reference/extensible-data/shapes/derive_cgp_data.md`, *Wiring of an unfinished
//! struct*: the provider reads the missing field.

use cgp::prelude::*;

use cgp::core::field::traits::HasBuilder;
#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello from {name}!")
    }
}

#[derive(CgpData)]
pub struct App {
    pub name: String,
    pub port: u16,
}

delegate_components! {
    App {
        GreeterComponent: GreetHello,
    }
}

pub fn greet_too_early() -> String {
    App::builder().greet()
}

fn main() {}
