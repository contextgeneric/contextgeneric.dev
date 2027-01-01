//! `docs/reference/extensible-data/maps/transform_map_fields.md`, *Errors*: an enum has no
//! fields to change.

use cgp::prelude::*;

use cgp::core::field::impls::IsPresent;

use cgp::core::field::traits::{HasExtractor, TransformMap, TransformMapFields};

pub struct Trim;

impl TransformMap<IsPresent, IsPresent, String> for Trim {
    fn transform_mapped(value: String) -> String {
        value.trim().to_owned()
    }
}

#[derive(CgpData)]
pub enum Name {
    Short(String),
    Long(String),
}

pub fn clean(name: Name) {
    TransformMapFields::<Trim, IsPresent>::transform_map_fields(name.to_extractor());
}

fn main() {}
