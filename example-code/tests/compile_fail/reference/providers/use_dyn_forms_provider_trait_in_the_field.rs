use cgp::prelude::*;

#[cgp_component(Greeter)]
#[derive_dyn]
pub trait CanGreet {
    fn greet(&self) -> String;
}

pub struct App {
    pub greeter: Box<dyn Greeter<App>>,
}

fn main() {}
