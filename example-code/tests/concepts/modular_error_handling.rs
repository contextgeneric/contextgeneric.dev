//! Code from `docs/concepts/modular-error-handling.md` — *Modular error handling*.

/// The page from the top. The contexts share its functions.
pub mod example {
    use cgp::prelude::*;

    use core::num::ParseIntError;

    #[cgp_fn]
    #[handle_error]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        if raw.is_empty() {
            return Err(raise_error!("no port given"));
        }

        raw.parse::<u16>()
            .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
    }

    use cgp_error_anyhow::UseAnyhowError;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }

    use cgp::core::error::error_type_provider;
    use cgp::extra::error::{DiscardDetail, RaiseFrom};

    #[derive(Debug)]
    pub enum AppError {
        InvalidNumber(ParseIntError),
        Other(String),
    }

    impl From<ParseIntError> for AppError {
        fn from(error: ParseIntError) -> Self {
            Self::InvalidNumber(error)
        }
    }

    impl From<FormattedArguments<'_>> for AppError {
        fn from(message: FormattedArguments<'_>) -> Self {
            Self::Other(message.arguments.to_string())
        }
    }

    pub struct StrictApp;

    delegate_components! {
        StrictApp {
            namespace DefaultNamespace;
            type @cgp.core.error.error_type_provider::Error = AppError;

            @cgp.core.error.raiser: RaiseFrom,
            @cgp.core.error.wrapper: DiscardDetail,
        }
    }

    #[cgp_fn]
    #[handle_error]
    pub fn parse_retries(raw: &str) -> Result<u8, Error> {
        raw.parse::<u8>().raise_error::<ParseIntError>()
    }

    #[cgp_fn]
    #[uses(ParsePort)]
    #[handle_error]
    pub fn parse_address(&self, path: &str, host: &str, port: &str) -> Result<String, Error> {
        let port = self.parse_port(port).wrap_error("in {path}")?;

        Ok(format!("{host}:{port}"))
    }

    use cgp::core::error::{
        ErrorRaiser, ErrorRaiserWithContext, ErrorRaiserWithContextComponent,
        ErrorTypeProviderComponent,
    };
    use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

    #[cgp_impl(new WithBatch<Inner>)]
    #[use_type(HasErrorType.Error)]
    impl<'a, Inner> ErrorRaiserWithContext<FormattedArguments<'a>>
    where
        Inner: for<'b> ErrorRaiser<Self, FormattedArguments<'b>>,
    {
        fn raise_error_with_context(
            &self,
            #[implicit] batch: &str,
            message: FormattedArguments<'a>,
        ) -> Error {
            Inner::raise_error(FormattedArguments::new(format_args!(
                "{} (batch {batch})",
                message.arguments
            )))
        }
    }

    #[derive(HasField)]
    pub struct NightlyImport {
        pub batch: String,
    }

    delegate_components! {
        NightlyImport {
            namespace DefaultNamespace;

            @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
            @cgp.core.error.raiser.ErrorRaiserWithContextComponent: WithBatch<RaiseAnyhowError>,
            @cgp.core.error.wrapper: RaiseAnyhowError,
        }
    }

    #[cgp_fn]
    #[handle_error]
    pub fn check_amount(&self, amount: u64, limit: u64) -> Result<(), Error> {
        if amount > limit {
            return Err(raise_error!("{amount} is above the limit of {limit}"));
        }

        Ok(())
    }

    #[test]
    fn an_application_with_anyhow() {
        let error = App.parse_port("80a").unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            "invalid port \"80a\": invalid digit found in string"
        );

        let error = App
            .parse_address("server.conf", "localhost", "80a")
            .unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            "in server.conf: invalid port \"80a\": invalid digit found in string"
        );
        assert_eq!(
            App.parse_address("server.conf", "localhost", "80").unwrap(),
            "localhost:80"
        );
        assert!(App::parse_retries("300").is_err());
    }

    #[test]
    fn an_application_with_an_enum() {
        assert_eq!(StrictApp.parse_port("80").unwrap(), 80);
        assert!(matches!(
            StrictApp.parse_port("80a"),
            Err(AppError::InvalidNumber(_))
        ));
        assert!(
            matches!(StrictApp.parse_port(""), Err(AppError::Other(text)) if text == "no port given")
        );
    }

    #[test]
    fn a_message_with_a_detail_of_the_context() {
        let import = NightlyImport {
            batch: "b7".to_owned(),
        };

        assert!(import.check_amount(10, 10).is_ok());
        assert_eq!(
            import.check_amount(11, 10).unwrap_err().to_string(),
            "11 is above the limit of 10 (batch b7)"
        );
    }
}

/// ## What the function asks for: the form without the attribute
pub mod what_the_function_asks_for {
    use core::num::ParseIntError;

    use cgp::prelude::*;

    #[cgp_fn]
    #[uses(CanRaiseError<ParseIntError>)]
    #[use_type(HasErrorType.Error)]
    pub fn parse_retries(raw: &str) -> Result<u8, Error> {
        raw.parse::<u8>().map_err(Self::raise_error)
    }

    #[test]
    fn both_forms_raise_the_same_error() {
        use super::example::{self, App};

        for raw in ["300", "x"] {
            let by_hand = <App as ParseRetries>::parse_retries(raw).unwrap_err();
            let by_attribute = <App as example::ParseRetries>::parse_retries(raw).unwrap_err();
            assert_eq!(by_hand.to_string(), by_attribute.to_string());
        }
    }
}

/// ## An error vocabulary of your own
pub mod an_error_vocabulary_of_your_own {
    use cgp::prelude::*;

    #[cgp_component(HttpErrorRaiser)]
    #[use_type(HasErrorType.Error)]
    pub trait CanRaiseHttpError<Status, Detail> {
        fn raise_http_error(status: Status, detail: Detail) -> Error;
    }

    // The page describes a handler and its wiring.
    use cgp_error_anyhow::UseAnyhowError;

    pub struct Unauthorized;

    #[cgp_impl(new StatusText)]
    #[handle_error]
    impl<'a> HttpErrorRaiser<Unauthorized, &'a str> {
        fn raise_http_error(_status: Unauthorized, detail: &'a str) -> Error {
            raise_error!("401 {detail}")
        }
    }

    #[cgp_fn]
    #[uses(CanRaiseHttpError<Unauthorized, &'static str>)]
    #[use_type(HasErrorType.Error)]
    pub fn open_account(&self) -> Result<(), Error> {
        Err(Self::raise_http_error(
            Unauthorized,
            "you must log in first",
        ))
    }

    pub struct WebApp;

    delegate_components! {
        WebApp {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            HttpErrorRaiserComponent: StatusText,
        }
    }

    #[test]
    fn the_status_reaches_the_error() {
        assert_eq!(
            WebApp.open_account().unwrap_err().to_string(),
            "401 you must log in first"
        );
    }
}
