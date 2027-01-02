use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct Person;
pub struct Robot;

#[cgp_impl(new GreetPerson)]
impl Greeter for Person {
    fn greet(&self) {
        println!("Hello, person!");
    }
}

delegate_and_check_components! {
    Robot {
        GreeterComponent: GreetPerson,
    }
}

fn main() {}
