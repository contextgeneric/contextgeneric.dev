//! Code from `docs/reference/extensible-data/extraction/extract_field.md` — *`ExtractField`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{ExtractField, HasExtractor};
    use cgp::prelude::*;

    #[derive(ExtractField)]
    pub enum Job {
        Queued,
        Running(u8),
        Failed(String),
    }

    pub fn progress(job: Job) -> u8 {
        match job
            .to_extractor()
            .extract_field(PhantomData::<Symbol!("Running")>)
        {
            Ok(percent) => percent,
            Err(_rest) => 0,
        }
    }

    #[test]
    fn only_a_running_job_has_progress() {
        assert_eq!(progress(Job::Running(40)), 40);
        assert_eq!(progress(Job::Queued), 0);
        assert_eq!(progress(Job::Failed(String::new())), 0);
    }
}
