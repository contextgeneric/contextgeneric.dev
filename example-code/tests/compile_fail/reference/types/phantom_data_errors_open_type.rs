//! `docs/reference/type-level/phantom_data.md`, *Errors*: nothing says which field is meant.

use cgp::prelude::*;

use cgp::core::field::traits::HasField;
#[derive(HasField)]
pub struct Person {
    pub name: String,
    pub age: u8,
}

pub fn print_name(person: &Person) {
    println!("{}", person.get_field(PhantomData));
}

fn main() {}
