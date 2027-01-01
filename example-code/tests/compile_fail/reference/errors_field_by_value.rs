use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetByName)]
impl Greeter {
    fn greet(&self, #[implicit] name: String) {
        println!("Hello, {name}!");
    }
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

delegate_and_check_components! {
    Person {
        GreeterComponent: GreetByName,
    }
}

fn main() {}
