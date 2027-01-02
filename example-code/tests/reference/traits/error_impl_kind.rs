//! Code from `docs/reference/traits/error_impl_kind.md` — `ErrorImplKind`.

pub mod example {
    use core::error::Error as StdError;

    use cgp::core::base::traits::ErrorImplKind;
    use cgp::core::base::types::{IsImplemented, IsUnimplemented};
    use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
    use cgp::prelude::*;

    #[derive(Debug, PartialEq)]
    pub struct AppError {
        pub text: String,
    }

    pub trait IntoAppError<Kind> {
        fn into_app_error(self) -> AppError;
    }

    impl<E: StdError> IntoAppError<IsImplemented> for E {
        fn into_app_error(self) -> AppError {
            AppError { text: format!("error: {self}") }
        }
    }

    impl IntoAppError<IsUnimplemented> for FormattedArguments<'_> {
        fn into_app_error(self) -> AppError {
            AppError { text: format!("message: {}", self.arguments) }
        }
    }

    #[cgp_impl(new RaiseAppError)]
    #[use_type(HasErrorType.{Error = AppError})]
    impl<E> ErrorRaiser<E>
    where
        E: ErrorImplKind + IntoAppError<E::Kind>,
    {
        fn raise_error(error: E) -> Error {
            error.into_app_error()
        }
    }

    use cgp::core::error::{
        ErrorRaiserWithContextComponent, RaiseErrorWithoutContext, error_type_provider,
    };

    use crate::reference::error_handling::example::ParsePort;

    pub struct App;

    delegate_components! {
        App {
            type error_type_provider::Error = AppError;
            ErrorRaiserComponent: RaiseAppError,
            ErrorRaiserWithContextComponent: RaiseErrorWithoutContext,
            [
                cgp::core::error::ErrorWrapperComponent,
                cgp::core::error::ErrorWrapperWithContextComponent,
            ]: cgp::extra::error::DiscardDetail,
        }
    }

    #[test]
    fn one_entry_serves_both_kinds() {
        assert_eq!(App.parse_port("").unwrap_err().text, "message: no port given");
        assert_eq!(
            App.parse_port("80a").unwrap_err().text,
            "error: invalid digit found in string"
        );
        assert_eq!(
            <App as CanRaiseError<_>>::raise_error(super::a_type_of_your_own::Rejected(404)).text,
            "rejected with 404"
        );
    }
}

pub mod a_type_of_your_own {
    use cgp::core::base::traits::ErrorImplKind;
    use cgp::core::base::types::IsUnimplemented;

    use super::example::{AppError, IntoAppError};

    pub struct Rejected(pub u16);

    impl ErrorImplKind for Rejected {
        type Kind = IsUnimplemented;
    }

    impl IntoAppError<IsUnimplemented> for Rejected {
        fn into_app_error(self) -> AppError {
            AppError { text: format!("rejected with {}", self.0) }
        }
    }
}
