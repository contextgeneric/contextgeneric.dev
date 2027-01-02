//! Code from `docs/reference/handlers/combinators/compose_handlers.md` — *`ComposeHandlers`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComposeHandlers, ComputerComponent};
    use cgp::prelude::*;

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

            @cgp.extra.handler.ComputerComponent: ComposeHandlers<ToFahrenheit, ShowDegrees>,
        }
    }

    pub fn display(celsius: f64) -> String {
        App.compute(PhantomData::<()>, celsius)
    }

    #[test]
    fn the_second_step_gets_the_first_output() {
        assert_eq!(display(21.5), "70.7°");
    }
}

/// ## Forms: each kind.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputerComponent, ComposeHandlers, ComputerComponent, HandlerComponent,
        TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::{ShowDegrees, ToFahrenheit};

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: ComposeHandlers<ToFahrenheit, ShowDegrees>,
            @cgp.extra.handler.TryComputerComponent: ComposeHandlers<ToFahrenheit, ShowDegrees>,
            @cgp.extra.handler.AsyncComputerComponent: ComposeHandlers<ToFahrenheit, ShowDegrees>,
            @cgp.extra.handler.HandlerComponent: ComposeHandlers<ToFahrenheit, ShowDegrees>,
        }
    }

    check_components! {
        App {
            [ComputerComponent, TryComputerComponent, AsyncComputerComponent, HandlerComponent]: ((), f64),
        }
    }
}
