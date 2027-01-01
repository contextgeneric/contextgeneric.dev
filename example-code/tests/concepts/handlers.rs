//! Code from `docs/concepts/handlers.md` — *Handlers*.

/// The functions at the top of the page.
pub mod with_functions {
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 1.8 + 32.0
    }

    pub fn show_degrees(degrees: f64) -> String {
        format!("{degrees:.1}°")
    }

    pub fn display(text: String) -> Result<String, anyhow::Error> {
        let celsius = parse_celsius(text)?;
        Ok(show_degrees(to_fahrenheit(celsius)))
    }

    #[test]
    fn the_functions_print_the_reading() {
        assert_eq!(display("21.5".to_owned()).unwrap(), "70.7°");
    }
}

/// The sections from ## A chain in the wiring on
pub mod chains {
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

    #[cgp_computer]
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 1.8 + 32.0
    }

    #[cgp_computer]
    pub fn show_degrees(degrees: f64) -> String {
        format!("{degrees:.1}°")
    }

    use cgp::extra::handler::{CanTryCompute, PipeHandlers, TryComputerComponent};
    use cgp_error_anyhow::UseAnyhowError;

    pub struct FahrenheitApp;

    delegate_components! {
        FahrenheitApp {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                PipeHandlers<Product![ParseCelsius, ToFahrenheit, ShowDegrees]>,
        }
    }

    pub struct CelsiusApp;

    delegate_components! {
        CelsiusApp {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                PipeHandlers<Product![ParseCelsius, ShowDegrees]>,
        }
    }

    pub fn display(text: String) -> Result<String, anyhow::Error> {
        FahrenheitApp.try_compute(PhantomData::<()>, text)
    }

    use cgp::extra::handler::{Computer, ComputerComponent, PromoteComputer};

    #[cgp_impl(new Calibrate)]
    impl<Code> Computer<Code, f64> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
            celsius + offset
        }
    }

    pub struct Show;
    pub struct Store;

    #[derive(HasField)]
    pub struct Station {
        pub offset: f64,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent.Show:
                PipeHandlers<Product![ParseCelsius, PromoteComputer<Calibrate>, ShowDegrees]>,
            @cgp.extra.handler.TryComputerComponent.Store:
                PipeHandlers<Product![ParseCelsius, PromoteComputer<Calibrate>]>,
        }
    }

    check_components! {
        FahrenheitApp {
            TryComputerComponent: ((), String),
        }
    }

    check_components! {
        Station {
            TryComputerComponent: [(Show, String), (Store, String)],
        }
    }

    #[test]
    fn each_application_runs_its_chain() {
        let text = || "21.5".to_owned();
        assert_eq!(display(text()).unwrap(), "70.7°");
        assert_eq!(
            CelsiusApp.try_compute(PhantomData::<()>, text()).unwrap(),
            "21.5°"
        );

        let wrong = || "warm".to_owned();
        assert!(display(wrong()).is_err());
        assert!(CelsiusApp.try_compute(PhantomData::<()>, wrong()).is_err());
    }

    #[test]
    fn the_code_names_the_computation() {
        let station = Station { offset: 0.5 };
        let text = || "21.5".to_owned();

        assert_eq!(
            station.try_compute(PhantomData::<Show>, text()).unwrap(),
            "22.0°"
        );
        assert_eq!(
            station.try_compute(PhantomData::<Store>, text()).unwrap(),
            22.0
        );
    }
}
