//! Code from `docs/reference/components/can_wrap_error_with_context.md`.

pub mod example {
    use cgp::core::error::{
        ErrorTypeProviderComponent, ErrorWrapperComponent, ErrorWrapperWithContext,
        ErrorWrapperWithContextComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

    #[cgp_impl(new WrapWithUser)]
    #[uses(CanWrapError<Detail>)]
    #[use_type(HasErrorType.{Error = anyhow::Error})]
    impl<Detail> ErrorWrapperWithContext<Detail> {
        fn wrap_error_with_context(
            &self,
            #[implicit] user: &str,
            error: Error,
            detail: Detail,
        ) -> Error {
            Self::wrap_error(error, detail).context(format!("user {user}"))
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub user: String,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
            @cgp.core.error.raiser: RaiseAnyhowError,
            @cgp.core.error.wrapper.ErrorWrapperComponent: RaiseAnyhowError,
            @cgp.core.error.wrapper.ErrorWrapperWithContextComponent: WrapWithUser,
        }
    }

    use crate::reference::error_handling::example::ParsePort;

    #[test]
    fn the_user_is_in_a_wrapped_error() {
        let app = App { user: "ada".to_owned() };
        assert_eq!(
            format!("{:#}", app.parse_port("80a").unwrap_err()),
            "user ada: invalid port \"80a\": invalid digit found in string"
        );
        assert_eq!(format!("{:#}", app.parse_port("").unwrap_err()), "no port given");
    }
}
