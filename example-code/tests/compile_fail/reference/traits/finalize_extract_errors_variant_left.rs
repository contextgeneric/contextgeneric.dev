//! `docs/reference/extensible-data/extraction/finalize_extract.md`, *Errors*: `Failed` is not
//! tried.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, FinalizeExtract, HasExtractor};

#[derive(ExtractField)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn bytes(download: Download) -> u64 {
    match download.to_extractor().extract_field(PhantomData::<Symbol!("Done")>) {
        Ok(bytes) => bytes,
        Err(rest) => rest.finalize_extract(),
    }
}

fn main() {}
