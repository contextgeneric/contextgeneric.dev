//! `docs/reference/extensible-data/extraction/from_variant.md`, *Errors*: the payload does not
//! say which variant.

use cgp::prelude::*;

use cgp::core::field::traits::FromVariant;

#[derive(FromVariant)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn done(bytes: u64) -> Download {
    Download::from_variant(PhantomData, bytes)
}

fn main() {}
