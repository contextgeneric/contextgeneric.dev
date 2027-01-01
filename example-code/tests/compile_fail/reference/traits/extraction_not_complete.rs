//! `docs/reference/extensible-data/extraction/index.md`, *Rules for the group*: two variants of
//! the job are left.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};

#[derive(ExtractField)]
pub enum Job {
    Queued,
    Running(u8),
    Failed(String),
}

pub fn finish(job: Job) {
    job.to_extractor()
        .extract_field(PhantomData::<Symbol!("Queued")>)
        .finalize_extract_result();
}

fn main() {}
