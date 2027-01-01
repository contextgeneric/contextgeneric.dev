//! `docs/reference/extensible-data/shapes/derive_extract_field.md`, *Errors*: the rest has
//! neither `Debug` nor `PartialEq`.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractor};

#[derive(Debug, PartialEq, ExtractField)]
pub enum Status {
    Active(u64),
    Closed,
}

pub fn check(status: Status) {
    assert_eq!(
        status
            .to_extractor()
            .extract_field(PhantomData::<Symbol!("Active")>),
        Ok(1)
    );
}

fn main() {}
