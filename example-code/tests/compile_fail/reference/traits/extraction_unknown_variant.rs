//! `docs/reference/extensible-data/extraction/index.md`, *Rules for the group*: a job has no
//! such variant.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractor};

#[derive(ExtractField)]
pub enum Job {
    Queued,
    Running(u8),
    Failed(String),
}

pub fn lost(job: Job) {
    let _ = job.to_extractor().extract_field(PhantomData::<Symbol!("Lost")>);
}

fn main() {}
