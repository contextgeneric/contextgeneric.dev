//! `docs/reference/namespaces/prefix.md`, *Forms*: the path takes no brackets.

use cgp::prelude::*;

#[cgp_component(Greeter)]
#[prefix(@app.[auth, api] in DefaultNamespace)]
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
