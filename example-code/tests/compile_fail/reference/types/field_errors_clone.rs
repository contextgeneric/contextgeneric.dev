//! `docs/reference/type-level/field.md`, *Forms*: a list of fields cannot be cloned.

use cgp::prelude::*;

use cgp::core::field::traits::ToFields;
#[derive(HasFields)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub fn clone_fields(person: Person) {
    let fields = person.to_fields().clone();
}

fn main() {}
