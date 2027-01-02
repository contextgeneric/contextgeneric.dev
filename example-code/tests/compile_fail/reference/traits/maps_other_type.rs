//! `docs/reference/extensible-data/maps/index.md`, *Example*: `Trim` has no impl for a `u16`.

use cgp::prelude::*;

use cgp::core::field::impls::IsPresent;
use cgp::core::field::traits::{FinalizeBuild, IntoBuilder, TransformMap, TransformMapFields};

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
    pub age: u16,
}

pub fn clean(contact: Contact) -> Contact {
    TransformMapFields::<Trim, IsPresent>::transform_map_fields(contact.into_builder())
        .finalize_build()
}

fn main() {}
