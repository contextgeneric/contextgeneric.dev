//! `docs/reference/extensible-data/extraction/index.md`, *The rest of a match*: `Download` got
//! a third variant.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};

pub fn bail<Partial>(partial: Partial) -> Result<Partial::Remainder, String>
where
    Partial: ExtractField<Symbol!("Failed"), Value = String>,
{
    match partial.extract_field(PhantomData) {
        Ok(message) => Err(message),
        Err(rest) => Ok(rest),
    }
}

#[derive(ExtractField)]
pub enum Download {
    Done(u64),
    Failed(String),
    Paused,
}

pub fn bytes(download: Download) -> Result<u64, String> {
    let bytes = bail(download.to_extractor())?
        .extract_field(PhantomData::<Symbol!("Done")>)
        .finalize_extract_result();

    Ok(bytes)
}

fn main() {}
