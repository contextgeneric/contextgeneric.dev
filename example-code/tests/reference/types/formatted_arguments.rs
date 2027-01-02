//! Code from `docs/reference/types/formatted_arguments.md` — `FormattedArguments`.

pub mod example {
    use cgp::core::error::{ErrorRaiser, ErrorRaiserComponent};
    use cgp::prelude::*;

    #[derive(Debug, PartialEq)]
    pub enum AppError {
        Message(String),
    }

    #[cgp_impl(new RaiseMessage)]
    #[use_type(HasErrorType.{Error = AppError})]
    impl<'a> ErrorRaiser<FormattedArguments<'a>> {
        fn raise_error(message: FormattedArguments<'a>) -> Error {
            AppError::Message(message.arguments.to_string())
        }
    }

    use cgp::core::error::error_type_provider;

    pub struct App;

    delegate_components! {
        App {
            type error_type_provider::Error = AppError;
            ErrorRaiserComponent: RaiseMessage,
        }
    }

    #[test]
    fn the_message_becomes_the_variant() {
        let port = 0;
        assert_eq!(
            App::raise(port),
            AppError::Message("port 0 is reserved".to_owned())
        );
    }

    impl App {
        fn raise(port: u16) -> AppError {
            <App as CanRaiseError<_>>::raise_error(FormattedArguments::new(format_args!(
                "port {port} is reserved"
            )))
        }
    }
}

pub mod forms {
    use cgp::prelude::*;

    #[test]
    fn debug_prints_the_text() {
        let file = "config.toml";
        let text = format!("{:?}", FormattedArguments::new(format_args!("cannot open {file}")));
        assert_eq!(text, "cannot open config.toml");
    }
}
