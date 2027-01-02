//! `docs/reference/fields/implicit.md`, *Errors*: an owned argument copies its field.

use cgp::prelude::*;

#[cgp_fn]
pub fn greeting(&self, #[implicit] name: String) -> String {
    name
}

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

pub fn greet(person: &Person) -> String {
    person.greeting()
}

fn main() {}
