//! Code from `docs/reference/handlers/dispatch/extract_field_and_handle.md` — *`ExtractFieldAndHandle`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::HasExtractor;
    use cgp::extra::dispatch::{ExtractFieldAndHandle, HandleFieldValue};
    use cgp::extra::handler::Computer;
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Reading {
        Temperature(f64),
        Humidity(u8),
    }

    #[cgp_computer]
    pub fn show_humidity(percent: u8) -> String {
        format!("{percent} %")
    }

    pub type OnHumidity =
        ExtractFieldAndHandle<Symbol!("Humidity"), HandleFieldValue<ShowHumidity>>;

    pub fn humidity(reading: Reading) -> Option<String> {
        OnHumidity::compute(&(), PhantomData::<()>, reading.to_extractor()).ok()
    }

    #[test]
    fn the_arm_has_one_variant() {
        assert_eq!(humidity(Reading::Humidity(40)).as_deref(), Some("40 %"));
        assert_eq!(humidity(Reading::Temperature(21.5)), None);
    }
}
