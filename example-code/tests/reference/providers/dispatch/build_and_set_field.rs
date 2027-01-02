//! Code from `docs/reference/handlers/dispatch/build_and_set_field.md` — *`BuildAndSetField`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::dispatch::{BuildAndSetField, BuildWithHandlers};
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Settings {
        pub sensor: String,
        pub width: usize,
    }

    #[cgp_producer]
    pub fn roof() -> String {
        "/dev/roof".to_owned()
    }

    #[cgp_producer]
    pub fn narrow() -> usize {
        20
    }

    pub struct RoofStation;

    delegate_components! {
        RoofStation {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: BuildWithHandlers<Settings, Product![
                BuildAndSetField<Symbol!("sensor"), Roof>,
                BuildAndSetField<Symbol!("width"), Narrow>,
            ]>,
        }
    }

    pub fn settings() -> Settings {
        RoofStation.compute(PhantomData::<()>, ())
    }

    #[test]
    fn each_field_is_set() {
        let settings = settings();

        assert_eq!(
            (settings.sensor.as_str(), settings.width),
            ("/dev/roof", 20)
        );
    }
}

/// ### A field from another.
pub mod a_field_from_another {
    use cgp::extra::dispatch::{BuildAndSetField, BuildWithHandlers};
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    use super::example::{Roof, Settings};

    use cgp::core::field::traits::HasField;

    #[cgp_computer]
    pub fn width_of_name<Partial>(partial: &Partial) -> usize
    where
        Partial: HasField<Symbol!("sensor"), Value = String>,
    {
        partial.get_field(PhantomData).len()
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: BuildWithHandlers<Settings, Product![
                BuildAndSetField<Symbol!("sensor"), Roof>,
                BuildAndSetField<Symbol!("width"), WidthOfName>,
            ]>,
        }
    }

    #[test]
    fn the_step_reads_the_earlier_field() {
        assert_eq!(App.compute(PhantomData::<()>, ()).width, 9);
    }
}
