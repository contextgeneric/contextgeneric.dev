//! Code from `docs/reference/extensible-data/extraction/finalize_extract.md` — *`FinalizeExtract`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{ExtractField, FinalizeExtract, HasExtractor};
    use cgp::prelude::*;

    #[derive(ExtractField)]
    pub enum Download {
        Done(u64),
        Failed(String),
    }

    pub fn summary(download: Download) -> String {
        match download
            .to_extractor()
            .extract_field(PhantomData::<Symbol!("Done")>)
        {
            Ok(bytes) => format!("{bytes} bytes"),
            Err(rest) => match rest.extract_field(PhantomData::<Symbol!("Failed")>) {
                Ok(message) => message,
                Err(rest) => rest.finalize_extract(),
            },
        }
    }

    #[test]
    fn both_variants_have_a_summary() {
        assert_eq!(summary(Download::Done(2)), "2 bytes");
        assert_eq!(summary(Download::Failed("lost".to_owned())), "lost");
    }
}

/// ## Forms: the last arm left out.
pub mod forms {
    use cgp::core::field::traits::{ExtractField, FinalizeExtract, HasExtractor};
    use cgp::prelude::*;

    use super::example::Download;

    pub fn message(download: Download) -> Option<String> {
        let Err(rest) = download
            .to_extractor()
            .extract_field(PhantomData::<Symbol!("Done")>)
        else {
            return None;
        };
        let Ok(message) = rest.extract_field(PhantomData::<Symbol!("Failed")>);

        Some(message)
    }

    pub fn last<Partial>(partial: Partial) -> Partial::Value
    where
        Partial: ExtractField<Symbol!("Failed"), Remainder: FinalizeExtract>,
    {
        match partial.extract_field(PhantomData) {
            Ok(value) => value,
            Err(rest) => rest.finalize_extract(),
        }
    }

    #[test]
    fn the_message_is_returned() {
        assert_eq!(
            message(Download::Failed("lost".to_owned())),
            Some("lost".to_owned())
        );
        assert_eq!(message(Download::Done(1)), None);
    }
}
