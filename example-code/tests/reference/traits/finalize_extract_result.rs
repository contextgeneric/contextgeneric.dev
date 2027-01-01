//! Code from `docs/reference/extensible-data/extraction/finalize_extract_result.md` — *`FinalizeExtractResult`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{ExtractField, FinalizeExtractResult, HasExtractor};
    use cgp::prelude::*;

    #[derive(ExtractField)]
    pub enum Length {
        Meters(f64),
        Feet(f64),
    }

    pub fn meters(length: Length) -> f64 {
        match length
            .to_extractor()
            .extract_field(PhantomData::<Symbol!("Meters")>)
        {
            Ok(meters) => meters,
            Err(rest) => {
                let feet = rest
                    .extract_field(PhantomData::<Symbol!("Feet")>)
                    .finalize_extract_result();

                feet * 0.3048
            }
        }
    }

    #[test]
    fn feet_become_meters() {
        assert_eq!(meters(Length::Meters(2.0)), 2.0);
        assert_eq!(meters(Length::Feet(10.0)), 3.048);
    }
}

/// ## Forms: a result that cannot fail.
pub mod forms {
    use cgp::core::field::traits::FinalizeExtractResult;

    pub fn widen(port: u16) -> u32 {
        u32::try_from(port).finalize_extract_result()
    }

    #[test]
    fn the_port_is_wider() {
        assert_eq!(widen(80), 80);
    }
}
