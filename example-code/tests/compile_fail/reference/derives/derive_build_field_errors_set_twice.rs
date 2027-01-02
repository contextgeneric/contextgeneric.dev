//! `docs/reference/extensible-data/shapes/derive_build_field.md`, *Forms*: each field is set
//! once.

use cgp::prelude::*;

use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
#[derive(BuildField)]
pub struct Person {
    pub first_name: String,
    pub last_name: String,
}

pub fn person(first_name: String, last_name: String) -> Person {
    Person::builder()
        .build_field(PhantomData::<Symbol!("first_name")>, first_name)
        .build_field(PhantomData::<Symbol!("first_name")>, last_name)
        .finalize_build()
}

fn main() {}
