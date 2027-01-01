//! Code from `docs/reference/handlers/combinators/return_input.md` — *`ReturnInput`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanTryCompute, PipeHandlers, ReturnInput, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

    #[cgp_computer]
    pub fn show_degrees(degrees: f64) -> String {
        format!("{degrees:.1}°")
    }

    pub type Display<Convert> = PipeHandlers<Product![ParseCelsius, Convert, ShowDegrees]>;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: Display<ReturnInput>,
        }
    }

    pub fn display(text: String) -> Result<String, anyhow::Error> {
        App.try_compute(PhantomData::<()>, text)
    }

    #[test]
    fn the_step_changes_nothing() {
        assert_eq!(display("21.5".to_owned()).unwrap(), "21.5°");
    }
}

/// ## Forms: each kind, for any input.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputerComponent, ComputerComponent, HandlerComponent, ReturnInput,
        TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: ReturnInput,
            @cgp.extra.handler.TryComputerComponent: ReturnInput,
            @cgp.extra.handler.AsyncComputerComponent: ReturnInput,
            @cgp.extra.handler.HandlerComponent: ReturnInput,
        }
    }

    check_components! {
        App {
            [ComputerComponent, TryComputerComponent, AsyncComputerComponent, HandlerComponent]: [((), f64), ((), String)],
        }
    }
}
