//! Code from `docs/reference/providers/error/raise_error_without_context.md`.

pub mod example {
    use core::num::ParseIntError;

    use anyhow::anyhow;
    use cgp::core::error::{
        ErrorRaiser, ErrorRaiserComponent, ErrorRaiserWithContextComponent,
        ErrorTypeProviderComponent, RaiseErrorWithoutContext,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowErrorType;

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
            ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
        }
    }

    check_components! {
        App {
            ErrorRaiserWithContextComponent: ParseIntError,
        }
    }

    #[test]
    fn the_plain_raiser_builds_the_error() {
        let error = "x".parse::<u16>().unwrap_err();
        assert_eq!(
            App.raise_error_with_context(error).to_string(),
            "not a number: invalid digit found in string"
        );
    }
}
