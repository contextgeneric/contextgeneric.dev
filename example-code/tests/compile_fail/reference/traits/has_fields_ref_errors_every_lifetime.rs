//! `docs/reference/extensible-data/shapes/has_fields_ref.md`, *Errors*: the bound refuses a
//! type that borrows.

use cgp::prelude::*;

use core::fmt::Display;

use cgp::core::field::traits::ToFieldsRef;
use cgp::core::field::types::{Cons, Field, Nil};

pub fn describe<T>(value: &T) -> String
where
    T: ToFieldsRef,
    for<'a> T::FieldsRef<'a>: DescribeEntries,
{
    value.to_fields_ref().describe_entries()
}

#[derive(HasFields)]
pub struct Word<'a> {
    pub text: &'a str,
}

pub fn describe_word(text: String) -> String {
    describe(&Word { text: &text })
}

pub trait DescribeEntries {
    fn describe_entries(&self) -> String;
}

impl DescribeEntries for Nil {
    fn describe_entries(&self) -> String {
        String::new()
    }
}

impl<Tag, Value, Rest> DescribeEntries for Cons<Field<Tag, Value>, Rest>
where
    Tag: Default + Display,
    Value: Display,
    Rest: DescribeEntries,
{
    fn describe_entries(&self) -> String {
        let Cons(field, rest) = self;

        format!(
            "{}={};{}",
            Tag::default(),
            field.value,
            rest.describe_entries()
        )
    }
}

fn main() {}
