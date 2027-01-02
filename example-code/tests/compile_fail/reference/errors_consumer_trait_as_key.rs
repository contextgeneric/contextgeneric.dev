use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self) {
        println!("Hello!");
    }
}

pub struct Person;

delegate_components! {
    Person {
        CanGreet: GreetHello,
    }
}

fn main() {}
