//! Code from `docs/reference/handlers/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/components/`.

/// ## Example.
pub mod example {
    use cgp::extra::handler::{CanTryCompute, PipeHandlers, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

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

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                PipeHandlers<Product![ParseCelsius, ToFahrenheit, ShowDegrees]>,
        }
    }

    pub fn display(text: String) -> Result<String, anyhow::Error> {
        App.try_compute(PhantomData::<()>, text)
    }

    #[test]
    fn the_chain_shows_fahrenheit() {
        assert_eq!(display("21.5".to_owned()).unwrap(), "70.7°");
        assert_eq!(
            display("warm".to_owned()).unwrap_err().to_string(),
            "invalid float literal"
        );
    }
}

/// ## Example: an application that displays Celsius.
pub mod another_application {
    use cgp::extra::handler::{CanTryCompute, PipeHandlers, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::{ParseCelsius, ShowDegrees};

    pub struct Celsius;

    delegate_components! {
        Celsius {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: PipeHandlers<Product![ParseCelsius, ShowDegrees]>,
        }
    }

    #[test]
    fn the_chain_leaves_a_step_out() {
        let shown = Celsius.try_compute(PhantomData::<()>, "21.5".to_owned());

        assert_eq!(shown.unwrap(), "21.5°");
    }
}
