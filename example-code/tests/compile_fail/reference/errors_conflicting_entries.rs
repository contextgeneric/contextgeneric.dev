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

#[cgp_impl(new GreetGoodbye)]
impl Greeter {
    fn greet(&self) {
        println!("Goodbye!");
    }
}

pub struct Person;

delegate_components! {
    Person {
        GreeterComponent: GreetHello,
        GreeterComponent: GreetGoodbye,
    }
}

fn main() {}
