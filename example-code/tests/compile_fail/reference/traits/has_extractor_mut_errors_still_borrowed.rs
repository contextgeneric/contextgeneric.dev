//! `docs/reference/extensible-data/extraction/has_extractor_mut.md`, *Forms*: the message is
//! still in use.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractorMut};

#[derive(ExtractField)]
pub enum Download {
    Done(u64),
    Failed(String),
}

pub fn clear(mut download: Download) {
    if let Ok(message) = download.extractor_mut().extract_field(PhantomData::<Symbol!("Failed")>) {
        drop(download);
        message.clear();
    }
}

fn main() {}
