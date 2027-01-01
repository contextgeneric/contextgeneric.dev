//! Code from `docs/reference/error-handling/index.md`, the page of the group.

pub mod example {
    use core::num::ParseIntError;

    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_fn]
    #[handle_error]
    pub fn parse_port(&self, raw: &str) -> Result<u16, Error> {
        if raw.is_empty() {
            return Err(raise_error!("no port given"));
        }

        raw.parse::<u16>()
            .raise_and_wrap_error::<ParseIntError>("invalid port {raw:?}")
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }

    pub fn main() {
        if let Err(error) = App.parse_port("80a") {
            println!("{error:#}");
        }
    }

    // Property: the error keeps its source, and prints the message in front of it.
    #[test]
    fn the_message_stands_before_the_source() {
        main();
        let error = App.parse_port("80a").unwrap_err();
        assert_eq!(
            format!("{error:#}"),
            "invalid port \"80a\": invalid digit found in string"
        );
        assert!(error.downcast_ref::<ParseIntError>().is_some());
        assert_eq!(App.parse_port("").unwrap_err().to_string(), "no port given");
        assert_eq!(App.parse_port("80").unwrap(), 80);
    }
}

/// ## One error type for each context
///
/// A function that calls another passes its error on with `?`.
pub mod one_error_type_for_each_context {
    use cgp::prelude::*;

    use super::example::{App, ParsePort};

    #[cgp_fn]
    #[uses(ParsePort)]
    #[use_type(HasErrorType.Error)]
    pub fn parse_address(&self, host: &str, port: &str) -> Result<String, Error> {
        let port = self.parse_port(port)?;
        Ok(format!("{host}:{port}"))
    }

    #[test]
    fn the_error_passes_through() {
        assert_eq!(App.parse_address("localhost", "80").unwrap(), "localhost:80");
        assert!(App.parse_address("localhost", "").is_err());
    }
}
