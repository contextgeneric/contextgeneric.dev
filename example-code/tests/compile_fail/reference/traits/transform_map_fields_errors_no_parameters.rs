//! `docs/reference/extensible-data/maps/transform_map_fields.md`, *Errors*: nothing names the
//! change.

use cgp::prelude::*;

use cgp::core::field::impls::IsPresent;

use cgp::core::field::traits::{IntoBuilder, TransformMap, TransformMapFields};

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
    let _ = contact.into_builder().transform_map_fields();
}

fn main() {}
