//! `docs/reference/extensible-data/extraction/index.md`, *Rules for the group*: the job is no
//! longer queued.

use cgp::prelude::*;

use cgp::core::field::traits::{ExtractField, HasExtractor};

#[derive(ExtractField)]
pub enum Job {
    Queued,
    Running(u8),
    Failed(String),
}

pub fn twice(job: Job) {
    if let Err(rest) = job.to_extractor().extract_field(PhantomData::<Symbol!("Queued")>) {
        let _ = rest.extract_field(PhantomData::<Symbol!("Queued")>);
    }
}

fn main() {}
