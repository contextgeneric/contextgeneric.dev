//! `docs/reference/extensible-data/maps/index.md`, *Rules for the group*: a struct is no
//! builder.

use cgp::prelude::*;

use cgp::core::field::impls::IsPresent;

use cgp::core::field::traits::{TransformMap, TransformMapFields};

pub struct Trim;

impl TransformMap<IsPresent, IsPresent, String> for Trim {
    fn transform_mapped(value: String) -> String {
        value.trim().to_owned()
    }
}

#[derive(CgpData)]
pub struct Contact {
    pub name: String,
    pub city: String,
}

pub fn clean(contact: Contact) {
    TransformMapFields::<Trim, IsPresent>::transform_map_fields(contact);
}

fn main() {}
