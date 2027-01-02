//! `docs/reference/extensible-data/extraction/extract_field.md`, *Errors*: the rest has no
//! `PartialEq`.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractor};

#[derive(Debug, PartialEq, ExtractField)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn check(download: Download) {
    assert_eq!(
        download.to_extractor().extract_field(PhantomData::<Symbol!("Done")>),
        Ok(1)
    );
}

fn main() {}
