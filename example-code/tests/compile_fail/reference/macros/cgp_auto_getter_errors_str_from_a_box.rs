//! `docs/reference/fields/cgp_auto_getter.md`, *Errors*: a `&str` getter reads only a `String`.
//! This is an open bug.

use cgp::prelude::*;

#[cgp_auto_getter]
pub trait HasName {
    fn name(&self) -> &str;
}

#[derive(HasField)]
pub struct Person {
    pub name: Box<str>,
}

pub fn name_of(person: &Person) -> &str {
    person.name()
}

fn main() {}
