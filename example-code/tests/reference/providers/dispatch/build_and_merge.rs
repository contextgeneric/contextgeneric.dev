//! Code from `docs/reference/handlers/dispatch/build_and_merge.md` — *`BuildAndMerge`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::dispatch::{BuildAndMerge, BuildAndSetField, BuildWithHandlers};
    use cgp::extra::handler::{
        CanCompute, ComputerComponent, Producer, ProducerComponent, PromoteProducer,
    };
    use cgp::prelude::*;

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

    #[cgp_impl(new ConfiguredSensor)]
    impl<Code> Producer<Code> {
        type Output = SensorPart;

        fn produce(&self, _code: PhantomData<Code>, #[implicit] sensor_path: &str) -> SensorPart {
            SensorPart {
                sensor: sensor_path.to_owned(),
                offset: 0.0,
            }
        }
    }

    #[cgp_producer]
    pub fn narrow() -> usize {
        20
    }

    #[derive(HasField)]
    pub struct Station {
        pub sensor_path: String,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: BuildWithHandlers<Settings, Product![
                BuildAndMerge<PromoteProducer<ConfiguredSensor>>,
                BuildAndSetField<Symbol!("width"), Narrow>,
            ]>,
        }
    }

    pub fn settings(station: &Station) -> Settings {
        station.compute(PhantomData::<()>, ())
    }

    #[test]
    fn the_part_reads_the_context() {
        let settings = settings(&Station {
            sensor_path: "/dev/cellar".to_owned(),
        });

        assert_eq!(
            (settings.sensor.as_str(), settings.offset, settings.width),
            ("/dev/cellar", 0.0, 20)
        );
    }
}
