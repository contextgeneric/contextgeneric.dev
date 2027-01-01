//! Code from `docs/reference/handlers/dispatch/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// ## Example.
pub mod example {
    use core::fmt::Display;

    use cgp::core::field::traits::StaticString;
    use cgp::core::field::types::Field;
    use cgp::extra::dispatch::MatchWithFieldHandlers;
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Reading {
        Temperature(f64),
        DewPoint(f64),
        Humidity(u8),
    }

    #[cgp_computer]
    pub fn show_reading<Name: StaticString, Value: Display>(reading: Field<Name, Value>) -> String {
        format!("{}: {}", Name::VALUE, reading.value)
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithFieldHandlers<ShowReading>,
        }
    }

    #[derive(CgpData)]
    pub enum Event {
        Started(u64),
    }

    #[test]
    fn the_name_stands_before_the_value() {
        assert_eq!(
            App.compute(PhantomData::<()>, Reading::DewPoint(11.5)),
            "DewPoint: 11.5"
        );
        assert_eq!(
            App.compute(PhantomData::<()>, Event::Started(3)),
            "Started: 3"
        );
    }
}

/// ## A struct from independent parts.
pub mod independent_parts {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    use cgp::extra::dispatch::BuildAndMergeOutputs;

    #[derive(CgpData)]
    pub struct Settings {
        pub sensor: String,
        pub offset: f64,
        pub width: usize,
    }

    #[derive(CgpData)]
    pub struct SensorPart {
        pub sensor: String,
        pub offset: f64,
    }

    #[derive(CgpData)]
    pub struct DisplayPart {
        pub width: usize,
    }

    #[cgp_producer]
    pub fn roof_sensor() -> SensorPart {
        SensorPart {
            sensor: "/dev/roof".to_owned(),
            offset: 0.5,
        }
    }

    #[cgp_producer]
    pub fn small_display() -> DisplayPart {
        DisplayPart { width: 20 }
    }

    pub struct RoofStation;

    delegate_components! {
        RoofStation {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                BuildAndMergeOutputs<Settings, Product![RoofSensor, SmallDisplay]>,
        }
    }

    #[test]
    fn the_parts_are_joined() {
        let settings = RoofStation.compute(PhantomData::<()>, ());

        assert_eq!(
            (settings.sensor.as_str(), settings.offset, settings.width),
            ("/dev/roof", 0.5, 20)
        );
    }
}

/// ## Rules for the group: a bundle around a matcher.
pub mod a_bundle_around_a_matcher {
    use cgp::extra::dispatch::{ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers};
    use cgp::extra::handler::{HandlerComponent, PromoteComputer, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[derive(CgpData)]
    pub enum Reading {
        Humidity(u8),
    }

    #[cgp_computer]
    pub fn show<Value: core::fmt::Display>(value: Value) -> String {
        value.to_string()
    }

    pub type Matcher = MatchWithHandlers<
        Product![ExtractFieldAndHandle<Symbol!("Humidity"), HandleFieldValue<Show>>],
    >;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: PromoteComputer<Matcher>,
            @cgp.extra.handler.HandlerComponent: PromoteComputer<Matcher>,
        }
    }

    check_components! {
        App {
            [TryComputerComponent, HandlerComponent]: ((), Reading),
        }
    }
}
