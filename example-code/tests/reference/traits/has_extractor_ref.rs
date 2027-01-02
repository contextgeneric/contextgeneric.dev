//! Code from `docs/reference/extensible-data/extraction/has_extractor_ref.md` — *`HasExtractorRef`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{ExtractField, HasExtractorRef};
    use cgp::prelude::*;

    pub fn message<'a, Event>(event: &'a Event) -> Option<&'a str>
    where
        Event: HasExtractorRef,
        Event::ExtractorRef<'a>: ExtractField<Symbol!("Failed"), Value = &'a String>,
    {
        event
            .extractor_ref()
            .extract_field(PhantomData)
            .ok()
            .map(String::as_str)
    }

    #[derive(ExtractField)]
    pub enum Job {
        Queued,
        Running(u8),
        Failed(String),
    }

    #[test]
    fn the_job_stays() {
        let job = Job::Failed("lost".to_owned());

        assert_eq!(message(&job), Some("lost"));
        assert_eq!(message(&job), Some("lost"));
        assert_eq!(message(&Job::Queued), None);
        assert_eq!(message(&Job::Running(1)), None);
    }
}

/// ## Errors: the bound for every lifetime, with an enum that borrows nothing.
pub mod errors {
    use cgp::core::field::traits::{ExtractField, HasExtractorRef};
    use cgp::prelude::*;

    pub fn is_number<T>(token: &T) -> bool
    where
        T: HasExtractorRef,
        for<'a> T::ExtractorRef<'a>: ExtractField<Symbol!("Number")>,
    {
        token.extractor_ref().extract_field(PhantomData).is_ok()
    }

    #[derive(ExtractField)]
    pub enum Word {
        Number(u64),
        Text(String),
    }

    #[test]
    fn an_enum_without_a_borrow_works() {
        assert!(is_number(&Word::Number(1)));
        assert!(!is_number(&Word::Text(String::new())));
    }
}
