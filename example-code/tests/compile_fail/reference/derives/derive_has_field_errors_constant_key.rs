//! `docs/reference/fields/derive_has_field.md`, *Errors*: a constant with the name of the
//! generated parameter. This is an open bug.

use cgp::prelude::*;

const key: u8 = 1;

#[derive(HasField)]
pub struct Person {
    pub name: String,
}

fn main() {}
