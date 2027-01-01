//! `docs/reference/fields/derive_has_field.md`, *Errors*: a `Deref` target of another crate
//! clashes with every field.

use cgp::prelude::*;

use std::ops::Deref;

#[derive(HasField)]
pub struct Name {
    pub value: String,
}

impl Deref for Name {
    type Target = String;

    fn deref(&self) -> &String {
        &self.value
    }
}

fn main() {}
