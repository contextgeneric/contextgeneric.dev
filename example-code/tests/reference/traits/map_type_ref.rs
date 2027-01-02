//! Code from `docs/reference/extensible-data/maps/map_type_ref.md` — *`MapTypeRef`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::{IsMut, IsRef};
    use cgp::core::field::traits::MapTypeRef;

    pub type Shared<'a> = <IsRef as MapTypeRef>::Map<'a, String>; // &'a String
    pub type Mutable<'a> = <IsMut as MapTypeRef>::Map<'a, String>; // &'a mut String

    #[test]
    fn each_name_is_the_type_beside_it() {
        let mut text = "a".to_owned();
        let mutable: Mutable = &mut text;
        mutable.push('b');
        let shared: Shared = &text;

        assert_eq!(shared, "ab");
    }
}

/// ## Forms: the marker in the type of each extractor.
pub mod forms {
    use cgp::core::field::impls::{IsMut, IsPresent, IsRef, IsVoid};
    use cgp::core::field::traits::{ExtractField, HasExtractorMut, HasExtractorRef};
    use cgp::prelude::*;

    #[derive(ExtractField)]
    pub enum Download {
        Done(u64),
        Failed(String),
    }

    pub fn rest(download: &Download) -> Option<__PartialRefDownload<'_, IsRef, IsVoid, IsPresent>> {
        download
            .extractor_ref()
            .extract_field(PhantomData::<Symbol!("Done")>)
            .err()
    }

    pub fn start(download: &mut Download) -> __PartialRefDownload<'_, IsMut, IsPresent, IsPresent> {
        download.extractor_mut()
    }

    #[test]
    fn the_failure_is_the_rest() {
        let mut download = Download::Failed(String::new());

        assert!(rest(&download).is_some());
        assert!(matches!(
            start(&mut download),
            __PartialRefDownload::Failed(_)
        ));
    }
}
