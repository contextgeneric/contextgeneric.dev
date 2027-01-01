//! Code from `docs/reference/providers/error/display_error.md` — `DisplayError`.

pub mod example {
    use core::num::ParseIntError;

    use cgp::core::error::{
        ErrorRaiserComponent, ErrorRaiserWithContextComponent, RaiseErrorWithoutContext,
        error_type_provider,
    };
    use cgp::extra::error::{DisplayError, RaiseFrom};
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
            type @cgp.core.error.error_type_provider::Error = String;

            @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
            @cgp.core.error.raiser.ErrorRaiserComponent.String: RaiseFrom,
            @cgp.core.error.raiser.ErrorRaiserComponent.ParseIntError: DisplayError,
            @cgp.core.error.raiser.ErrorRaiserComponent.<'a> FormattedArguments<'a>: DisplayError,
        }
    }

    check_components! {
        App {
            ErrorRaiserWithContextComponent: [String, ParseIntError, FormattedArguments<'static>],
        }
    }

    #[test]
    fn the_source_becomes_text() {
        let error = "x".parse::<u16>().unwrap_err();
        assert_eq!(App.raise_error_with_context(error), "invalid digit found in string");
        let port = 0;
        assert_eq!(
            App.raise_error_with_context(FormattedArguments::new(format_args!("port {port}"))),
            "port 0"
        );
    }
}
