//! Code from `docs/reference/providers/error/raise_infallible.md` — `RaiseInfallible`.

pub mod example {
    use core::convert::Infallible;
    use core::num::TryFromIntError;

    use cgp::core::error::{
        ErrorRaiserComponent, ErrorRaiserWithContextComponent, RaiseErrorWithoutContext,
        error_type_provider,
    };
    use cgp::extra::error::{RaiseFrom, RaiseInfallible};
    use cgp::prelude::*;

    #[derive(Debug)]
    pub enum AppError {
        OutOfRange,
    }

    impl From<TryFromIntError> for AppError {
        fn from(_: TryFromIntError) -> Self {
            Self::OutOfRange
        }
    }

    #[cgp_fn]
    #[handle_error(Number::Error)]
    pub fn to_port<Number: TryInto<u16>>(&self, number: Number) -> Result<u16, Error> {
        number.try_into().raise_error()
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
            type @cgp.core.error.error_type_provider::Error = AppError;

            @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
            @cgp.core.error.raiser.ErrorRaiserComponent.TryFromIntError: RaiseFrom,
            @cgp.core.error.raiser.ErrorRaiserComponent.Infallible: RaiseInfallible,
        }
    }

    check_components! {
        App {
            ErrorRaiserWithContextComponent: [TryFromIntError, Infallible],
        }
    }

    #[test]
    fn both_numbers_convert() {
        assert_eq!(App.to_port(80u8).unwrap(), 80);
        assert!(matches!(App.to_port(70_000u32), Err(AppError::OutOfRange)));
    }
}
