//! `docs/reference/namespaces/prefix.md`, *Forms*: the macro adds the key itself.

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app.GreeterComponent in DefaultNamespace)]
pub trait CanGreet {
    fn greet(&self) -> String;
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) -> String {
        "Hello!".to_owned()
    }
}

fn main() {}
