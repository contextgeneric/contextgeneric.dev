//! `docs/reference/extensible-data/builder-traits/build_field.md`, *Errors*: the first name is
//! set two times.

use cgp::prelude::*;

use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn person(first_name: String, last_name: String) -> Person {
    Person::builder()
        .build_field(PhantomData::<Symbol!("first_name")>, last_name)
        .build_field(PhantomData::<Symbol!("first_name")>, first_name)
        .finalize_build()
}

fn main() {}
