//! `docs/reference/extensible-data/extraction/finalize_extract_result.md`, *Errors*: the trait
//! is not in scope.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractor};

#[derive(ExtractField)]
pub enum Length {
    Meters(f64),
    Feet(f64),
}

pub fn meters(length: Length) -> f64 {
    match length.to_extractor().extract_field(PhantomData::<Symbol!("Meters")>) {
        Ok(meters) => meters,
        Err(rest) => {
            let feet = rest
                .extract_field(PhantomData::<Symbol!("Feet")>)
                .finalize_extract_result();

            feet * 0.3048
        }
    }
}

fn main() {}
