use cgp::core::component::UseContext;
use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

pub struct Person;

delegate_and_check_components! {
    Person {
        GreeterComponent: UseContext,
    }
}

fn main() {}
