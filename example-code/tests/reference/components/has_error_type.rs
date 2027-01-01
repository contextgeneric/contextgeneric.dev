//! Code from `docs/reference/components/has_error_type.md` — `HasErrorType`.

pub mod example {
    use cgp::core::error::error_type_provider;
    use cgp::prelude::*;

    #[cgp_component(Validator)]
    #[use_type(HasErrorType.Error)]
    pub trait CanValidate {
        fn validate(&self) -> Result<(), Error>;
    }

    pub struct App;

    delegate_components! {
        App {
            type error_type_provider::Error = anyhow::Error;
        }
    }

    pub fn same_type(error: <App as HasErrorType>::Error) -> anyhow::Error {
        error
    }
}

pub mod in_default_namespace {
    use cgp::core::error::error_type_provider;
    use cgp::prelude::*;

    #[derive(Debug)]
    pub enum AppError {
        Offline,
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
            type @cgp.core.error.error_type_provider::Error = AppError;
        }
    }

    pub fn same_type(error: <App as HasErrorType>::Error) -> AppError {
        error
    }
}

pub mod direct_impl {
    use cgp::prelude::*;

    pub struct App;

    impl HasErrorType for App {
        type Error = anyhow::Error;
    }
}

pub mod error_only {
    use core::num::ParseIntError;

    use cgp::core::error::{ErrorOf, ErrorOnly};
    use cgp::prelude::*;

    pub fn parse_port<Context>(raw: &str) -> Result<u16, ErrorOf<Context>>
    where
        Context: HasErrorType<Error: From<ParseIntError>>,
    {
        Ok(raw.parse::<u16>()?)
    }

    #[test]
    fn test_parse_port() {
        assert_eq!(parse_port::<ErrorOnly<ParseIntError>>("80"), Ok(80));
    }
}
