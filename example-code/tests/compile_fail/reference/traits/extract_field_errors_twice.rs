//! `docs/reference/extensible-data/extraction/extract_field.md`, *Errors*: one variant is left,
//! and it is not `Done`.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractor};

#[derive(ExtractField)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn twice(download: Download) {
    if let Err(rest) = download.to_extractor().extract_field(PhantomData::<Symbol!("Done")>) {
        let _ = rest.extract_field(PhantomData::<Symbol!("Done")>);
    }
}

fn main() {}
