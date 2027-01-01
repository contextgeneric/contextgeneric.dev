//! Code from `docs/reference/components/can_raise_error.md` — `CanRaiseError`.

pub mod example {
    use core::num::ParseIntError;

    use cgp::prelude::*;

    #[cgp_fn]
    #[uses(CanRaiseError<ParseIntError>)]
    #[use_type(HasErrorType.Error)]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        raw.parse().map_err(Self::raise_error)
    }
}

pub mod one_provider_for_each_source_type {
    use core::num::ParseIntError;

    use cgp::core::error::{
        ErrorRaiserComponent, ErrorRaiserWithContextComponent, ErrorTypeProviderComponent,
        RaiseErrorWithoutContext,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::{DisplayAnyhowError, RaiseAnyhowError, UseAnyhowErrorType};

    use super::example::ParsePort;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
            @cgp.core.error.wrapper: RaiseAnyhowError,
            @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
            @cgp.core.error.raiser.ErrorRaiserComponent.ParseIntError: RaiseAnyhowError,
            @cgp.core.error.raiser.ErrorRaiserComponent.String: DisplayAnyhowError,
        }
    }

    check_components! {
        App {
            ErrorRaiserComponent: [ParseIntError, String],
            ErrorRaiserWithContextComponent: [ParseIntError, String],
        }
    }

    #[test]
    fn each_source_reaches_its_provider() {
        assert!(App.parse_port("x").unwrap_err().is::<ParseIntError>());
        assert_eq!(
            <App as CanRaiseError<String>>::raise_error("no port".to_owned()).to_string(),
            "no port"
        );
    }
}

pub mod a_raiser_of_your_own {
    use core::num::ParseIntError;

    use anyhow::anyhow;
    use cgp::core::error::{
        ErrorRaiser, ErrorRaiserComponent, ErrorTypeProviderComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowErrorType;

    use super::example::ParsePort;

    #[cgp_impl(new RaiseParseError)]
    #[use_type(HasErrorType.{Error = anyhow::Error})]
    impl ErrorRaiser<ParseIntError> {
        fn raise_error(error: ParseIntError) -> Error {
            anyhow!("not a number: {error}")
        }
    }

    pub struct App;

    delegate_components! {
        App {
            ErrorTypeProviderComponent: UseAnyhowErrorType,
            ErrorRaiserComponent: RaiseParseError,
        }
    }

    #[test]
    fn the_raiser_builds_the_error() {
        assert_eq!(
            App.parse_port("x").unwrap_err().to_string(),
            "not a number: invalid digit found in string"
        );
    }
}
