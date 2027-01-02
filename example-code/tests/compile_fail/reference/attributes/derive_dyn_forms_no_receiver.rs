use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(name: &str) -> String;
}

fn main() {}
