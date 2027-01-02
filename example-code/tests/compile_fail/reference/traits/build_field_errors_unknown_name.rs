//! `docs/reference/extensible-data/builder-traits/build_field.md`, *Errors*: the struct has no
//! such field.

use cgp::prelude::*;

use cgp::core::field::traits::{BuildField, HasBuilder};

#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn with_age() {
    Person::builder().build_field(PhantomData::<Symbol!("age")>, 36u8);
}

fn main() {}
