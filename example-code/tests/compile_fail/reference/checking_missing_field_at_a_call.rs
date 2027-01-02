//! `docs/reference/checking/index.md`, *Why a table is not checked*: the call does not name the
//! missing field.

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetHello)]
impl Greeter {
    fn greet(&self, #[implicit] name: &str) {
        println!("Hello, {name}!");
    }
}

#[derive(HasField)]
pub struct Person {
    pub first_name: String,
}

delegate_components! {
    Person {
        GreeterComponent: GreetHello,
    }
}

pub fn call(person: &Person) {
    person.greet();
}

fn main() {}
