//! Code from `docs/reference/components/can_raise_error_with_context.md`.

pub mod example {
    use cgp::core::error::{
        ErrorRaiserComponent, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
        ErrorTypeProviderComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

    #[cgp_impl(new RaiseWithSession)]
    #[uses(CanRaiseError<SourceError>)]
    #[use_type(HasErrorType.{Error = anyhow::Error})]
    impl<SourceError> ErrorRaiserWithContext<SourceError> {
        fn raise_error_with_context(
            &self,
            #[implicit] session: u64,
            error: SourceError,
        ) -> Error {
            Self::raise_error(error).context(format!("session {session}"))
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub session: u64,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
            @cgp.core.error.wrapper: RaiseAnyhowError,
            @cgp.core.error.raiser.ErrorRaiserComponent: RaiseAnyhowError,
            @cgp.core.error.raiser.ErrorRaiserWithContextComponent: RaiseWithSession,
        }
    }

    use crate::reference::error_handling::example::ParsePort;

    #[test]
    fn the_session_is_in_the_error() {
        let app = App { session: 7 };
        assert_eq!(
            format!("{:#}", app.parse_port("").unwrap_err()),
            "session 7: no port given"
        );
        assert_eq!(
            format!("{:#}", app.parse_port("80a").unwrap_err()),
            "invalid port \"80a\": session 7: invalid digit found in string"
        );
    }
}
