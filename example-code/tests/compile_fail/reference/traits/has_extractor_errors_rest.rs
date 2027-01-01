//! `docs/reference/extensible-data/extraction/has_extractor.md`, *Forms*: the rest of a match
//! is another type.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractor};

#[derive(ExtractField)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn back(download: Download) {
    if let Err(rest) = download.to_extractor().extract_field(PhantomData::<Symbol!("Done")>) {
        let _ = Download::from_extractor(rest);
    }
}

fn main() {}
