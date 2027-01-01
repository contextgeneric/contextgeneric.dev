//! `docs/reference/extensible-data/shapes/has_fields.md`, *Forms*: the path has to name the
//! trait.

use cgp::prelude::*;

use cgp::core::field::traits::HasFields;

#[derive(HasFields)]
pub struct Person {
    pub name: String,
}

pub type PersonFields = Person::Fields;

fn main() {}
