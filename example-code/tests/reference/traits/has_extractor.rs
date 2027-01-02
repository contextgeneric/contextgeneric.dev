//! Code from `docs/reference/extensible-data/extraction/has_extractor.md` — *`HasExtractor`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{ExtractField, HasExtractor};
    use cgp::prelude::*;

    pub fn into_message<Event>(event: Event) -> Option<String>
    where
        Event: HasExtractor<Extractor: ExtractField<Symbol!("Failed"), Value = String>>,
    {
        event.to_extractor().extract_field(PhantomData).ok()
    }

    #[derive(ExtractField)]
    pub enum Download {
        Done(u64),
        Failed(String),
    }

    #[test]
    fn a_message_is_moved_out() {
        assert_eq!(
            into_message(Download::Failed("lost".to_owned())),
            Some("lost".to_owned())
        );
        assert_eq!(into_message(Download::Done(1)), None);
    }
}

/// ## Forms: there and back.
pub mod forms {
    use cgp::core::field::traits::HasExtractor;

    use super::example::Download;

    pub fn round_trip<E: HasExtractor>(value: E) -> E {
        E::from_extractor(value.to_extractor())
    }

    #[test]
    fn the_enum_comes_back() {
        assert!(matches!(round_trip(Download::Done(1)), Download::Done(1)));
    }
}
