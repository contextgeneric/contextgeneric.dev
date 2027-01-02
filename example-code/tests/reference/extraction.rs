//! Code from `docs/reference/extensible-data/extraction/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// ## Example.
pub mod example {
    use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
    use cgp::prelude::*;

    pub fn bail<Partial>(partial: Partial) -> Result<Partial::Remainder, String>
    where
        Partial: ExtractField<Symbol!("Failed"), Value = String>,
    {
        match partial.extract_field(PhantomData) {
            Ok(message) => Err(message),
            Err(rest) => Ok(rest),
        }
    }

    #[derive(ExtractField)]
    pub enum Download {
        Done(u64),
        Failed(String),
    }

    pub fn bytes(download: Download) -> Result<u64, String> {
        let bytes = bail(download.to_extractor())?
            .extract_field(PhantomData::<Symbol!("Done")>)
            .finalize_extract_result();

        Ok(bytes)
    }

    #[derive(ExtractField)]
    pub enum Job {
        Queued,
        Running(u8),
        Failed(String),
    }

    #[test]
    fn a_download_has_bytes_or_a_message() {
        assert_eq!(bytes(Download::Done(4)), Ok(4));
        assert_eq!(
            bytes(Download::Failed("lost".to_owned())),
            Err("lost".to_owned())
        );
    }

    #[test]
    fn a_job_can_use_it_too() {
        let rest = bail(Job::Running(3).to_extractor());

        assert!(rest.is_ok_and(|rest| {
            rest.extract_field(PhantomData::<Symbol!("Running")>)
                .is_ok()
        }));
        assert!(bail(Job::Failed("lost".to_owned()).to_extractor()).is_err());
        assert!(bail(Job::Queued.to_extractor()).is_ok());
    }
}

/// ## The rest of a match: the three types of the table.
pub mod the_rest_of_a_match {
    use cgp::core::field::impls::{IsPresent, IsVoid};
    use cgp::core::field::traits::{ExtractField, HasExtractor};
    use cgp::prelude::*;

    use super::example::{__PartialDownload, Download, bail};

    pub fn first(download: Download) -> __PartialDownload<IsPresent, IsPresent> {
        download.to_extractor()
    }

    pub fn second(download: Download) -> Result<__PartialDownload<IsPresent, IsVoid>, String> {
        bail(download.to_extractor())
    }

    pub fn third(
        rest: __PartialDownload<IsPresent, IsVoid>,
    ) -> Result<u64, __PartialDownload<IsVoid, IsVoid>> {
        rest.extract_field(PhantomData::<Symbol!("Done")>)
    }

    #[test]
    fn the_value_stays_the_same() {
        let rest = second(Download::Done(4));

        assert!(rest.is_ok_and(|rest| third(rest).is_ok()));
        assert!(matches!(
            first(Download::Done(4)),
            __PartialDownload::Done(4)
        ));
    }
}
