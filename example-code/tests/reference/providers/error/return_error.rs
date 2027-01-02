//! Code from `docs/reference/providers/error/return_error.md` — `ReturnError`.

pub mod example {
    use core::num::ParseIntError;

    use cgp::core::error::{
        ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
        RaiseErrorWithoutContext,
    };
    use cgp::extra::error::ReturnError;
    use cgp::prelude::*;
    use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

    #[cgp_fn]
    #[handle_error(StepError)]
    pub fn run_step<StepError>(
        &self,
        step: fn() -> Result<(), StepError>,
    ) -> Result<(), Error> {
        step().raise_error()
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
            @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
            @cgp.core.error.raiser.ErrorRaiserComponent.anyhow::Error: ReturnError,
            @cgp.core.error.raiser.ErrorRaiserComponent.ParseIntError: RaiseAnyhowError,
        }
    }

    check_components! {
        App {
            ErrorRaiserWithContextComponent: [anyhow::Error, ParseIntError],
        }
    }

    #[test]
    fn the_error_is_returned_as_it_is() {
        fn connect() -> anyhow::Result<()> {
            anyhow::bail!("offline")
        }

        fn parse() -> Result<(), ParseIntError> {
            "x".parse::<u16>().map(|_| ())
        }

        assert_eq!(App.run_step(connect).unwrap_err().to_string(), "offline");
        assert!(App.run_step(parse).unwrap_err().is::<ParseIntError>());
    }
}
