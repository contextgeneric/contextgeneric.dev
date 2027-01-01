//! `docs/reference/fields/implicit.md`, *Errors*: `UseField` lends a field, and an owned
//! argument needs a value.

use cgp::prelude::*;

use cgp::core::field::impls::UseField;

#[cgp_fn]
pub fn age(&self, #[implicit(UseField<Symbol!("age")>)] years: u8) -> u8 {
    years
}

#[derive(HasField)]
pub struct Person {
    pub age: u8,
}

pub fn age_of(person: &Person) -> u8 {
    person.age()
}

fn main() {}
