//! `docs/reference/extensible-data/shapes/from_fields.md`, *Forms*: two orders are two types.

use cgp::prelude::*;

use cgp::core::field::traits::{FromFields, ToFields};
#[derive(HasFields)]
pub struct ConfigFile {
    pub host: String,
    pub port: u16,
}

#[derive(HasFields)]
pub struct Endpoint {
    pub port: u16,
    pub host: String,
}

pub fn convert<Source, Target>(source: Source) -> Target
where
    Source: ToFields,
    Target: FromFields<Fields = Source::Fields>,
{
    Target::from_fields(source.to_fields())
}

pub fn endpoint(file: ConfigFile) -> Endpoint {
    convert(file)
}

fn main() {}
