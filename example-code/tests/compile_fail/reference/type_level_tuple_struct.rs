//! `docs/reference/type-level/index.md`, *Lists that generic code walks*: the field of a tuple
//! struct has an `Index`, which has no text.

use cgp::core::field::traits::{HasFields, StaticString};
use cgp::core::field::types::{Cons, Field, Nil};
use cgp::prelude::*;

pub trait FieldNames {
    fn field_names() -> Vec<&'static str>;
}

impl FieldNames for Nil {
    fn field_names() -> Vec<&'static str> {
        Vec::new()
    }
}

impl<Tag, Value, Rest> FieldNames for Cons<Field<Tag, Value>, Rest>
where
    Tag: StaticString,
    Rest: FieldNames,
{
    fn field_names() -> Vec<&'static str> {
        let mut names = vec![Tag::VALUE];
        names.extend(Rest::field_names());
        names
    }
}

#[derive(HasFields)]
pub struct Pair(pub String, pub u8);

fn main() {
    <Pair as HasFields>::Fields::field_names();
}
