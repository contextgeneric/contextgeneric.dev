//! `docs/reference/fields/has_field.md`, *Errors*: with a single field, rustc compares the
//! names character by character.

use cgp::prelude::*;

use cgp::core::field::traits::HasField;

#[derive(HasField)]
pub struct Person {
    pub title: String,
}

pub fn name_of(person: &Person) -> &String {
    person.get_field(PhantomData::<Symbol!("name")>)
}

fn main() {}
