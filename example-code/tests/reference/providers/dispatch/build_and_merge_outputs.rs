//! Code from `docs/reference/handlers/dispatch/build_and_merge_outputs.md` — *`BuildAndMergeOutputs`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::dispatch::BuildAndMergeOutputs;
    use cgp::extra::handler::{CanTryCompute, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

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

    #[cgp_producer]
    pub fn roof_sensor() -> SensorPart {
        SensorPart {
            sensor: "/dev/roof".to_owned(),
            offset: 0.5,
        }
    }

    #[cgp_producer]
    pub fn found_sensor() -> Result<SensorPart, anyhow::Error> {
        anyhow::bail!("no sensor is connected")
    }

    #[derive(CgpData)]
    pub struct DisplayPart {
        pub width: usize,
    }

    #[cgp_producer]
    pub fn small_display() -> DisplayPart {
        DisplayPart { width: 20 }
    }

    pub struct RoofStation;

    delegate_components! {
        RoofStation {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                BuildAndMergeOutputs<Settings, Product![RoofSensor, SmallDisplay]>,
        }
    }

    pub struct PortableStation;

    delegate_components! {
        PortableStation {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                BuildAndMergeOutputs<Settings, Product![FoundSensor, SmallDisplay]>,
        }
    }

    #[test]
    fn each_station_has_its_sensor() {
        let settings = RoofStation.try_compute(PhantomData::<()>, ()).ok().unwrap();

        assert_eq!(
            (settings.sensor.as_str(), settings.offset, settings.width),
            ("/dev/roof", 0.5, 20)
        );

        let error = PortableStation
            .try_compute(PhantomData::<()>, ())
            .err()
            .unwrap();

        assert_eq!(error.to_string(), "no sensor is connected");
    }
}

/// ## Forms: an async provider.
pub mod forms {
    use cgp::extra::dispatch::BuildAndMergeOutputs;
    use cgp::extra::handler::{CanHandle, HandlerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::{DisplayPart, RoofSensor, Settings};

    #[cgp_computer]
    pub async fn find_display<Partial>(_partial: Partial) -> Result<DisplayPart, anyhow::Error> {
        tokio::task::yield_now().await;
        Ok(DisplayPart { width: 9 })
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerComponent: BuildAndMergeOutputs<Settings, Product![RoofSensor, FindDisplay]>,
        }
    }

    #[tokio::test]
    async fn the_part_is_awaited() {
        assert_eq!(
            App.handle(PhantomData::<()>, ()).await.ok().unwrap().width,
            9
        );
    }
}
