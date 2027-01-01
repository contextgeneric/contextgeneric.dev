//! Code from `docs/reference/handlers/dispatch/build_with_handlers.md` — *`BuildWithHandlers`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::dispatch::{BuildAndMerge, BuildAndSetField, BuildWithHandlers};
    use cgp::extra::handler::{CanCompute, ComputerComponent};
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

    #[cgp_producer]
    pub fn roof_sensor() -> SensorPart {
        SensorPart {
            sensor: "/dev/roof".to_owned(),
            offset: 0.5,
        }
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
                BuildAndMerge<RoofSensor>,
                BuildAndSetField<Symbol!("width"), Narrow>,
            ]>,
        }
    }

    pub fn settings() -> Settings {
        RoofStation.compute(PhantomData::<()>, ())
    }

    #[test]
    fn the_steps_fill_every_field() {
        let settings = settings();

        assert_eq!(
            (settings.sensor.as_str(), settings.offset, settings.width),
            ("/dev/roof", 0.5, 20)
        );
    }
}

/// ## Forms: a derive of the builder alone, each kind, and any input.
pub mod forms {
    use cgp::extra::dispatch::{BuildAndSetField, BuildWithHandlers};
    use cgp::extra::handler::{
        CanTryCompute, ComputerComponent, HandlerComponent, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[derive(BuildField)]
    pub struct Size {
        pub width: usize,
    }

    #[cgp_producer]
    pub fn unknown() -> Result<usize, anyhow::Error> {
        anyhow::bail!("no width")
    }

    #[cgp_producer]
    pub fn narrow() -> usize {
        20
    }

    pub type Narrowed =
        BuildWithHandlers<Size, Product![BuildAndSetField<Symbol!("width"), Narrow>]>;
    pub type Failed =
        BuildWithHandlers<Size, Product![BuildAndSetField<Symbol!("width"), Unknown>]>;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: Narrowed,
            @cgp.extra.handler.HandlerComponent: Narrowed,
            @cgp.extra.handler.TryComputerComponent: Failed,
        }
    }

    check_components! {
        App {
            [ComputerComponent, HandlerComponent]: [((), ()), ((), String)],
        }
    }

    #[test]
    fn the_error_of_a_step_ends_the_build() {
        let error = App.try_compute(PhantomData::<()>, ()).err().unwrap();

        assert_eq!(error.to_string(), "no width");
    }
}
