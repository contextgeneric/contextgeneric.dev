//! Code from `docs/reference/extensible-data/extraction/has_extractor_mut.md` — *`HasExtractorMut`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{ExtractField, HasExtractorMut};
    use cgp::prelude::*;

    pub fn clear_message<'a, Event>(event: &'a mut Event)
    where
        Event: HasExtractorMut,
        Event::ExtractorMut<'a>: ExtractField<Symbol!("Failed"), Value = &'a mut String>,
    {
        if let Ok(message) = event.extractor_mut().extract_field(PhantomData) {
            message.clear();
        }
    }

    #[derive(ExtractField)]
    pub enum Download {
        Done(u64),
        Failed(String),
    }

    #[test]
    fn the_message_is_empty() {
        let mut download = Download::Failed("lost".to_owned());
        clear_message(&mut download);

        assert!(matches!(&download, Download::Failed(message) if message.is_empty()));

        let mut download = Download::Done(1);
        clear_message(&mut download);

        assert!(matches!(download, Download::Done(1)));
    }
}
