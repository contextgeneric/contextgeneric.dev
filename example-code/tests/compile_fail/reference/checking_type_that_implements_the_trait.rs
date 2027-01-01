//! `docs/reference/checking/index.md`, *When to use it*: the type implements the trait itself,
//! and its table has no entry.

use cgp::prelude::*;

#[cgp_component(Greeter)]
pub trait CanGreet {
    fn greet(&self);
}

#[cgp_impl(new GreetAny)]
impl Greeter {
    fn greet(&self) {}
}

pub struct Person;

impl CanGreet for Person {
    fn greet(&self) {}
}

check_components! {
    Person {
        GreeterComponent,
    }
}

fn main() {}
