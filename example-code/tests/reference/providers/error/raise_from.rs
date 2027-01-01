//! Code from `docs/reference/providers/error/raise_from.md` — `RaiseFrom`.

pub mod example {
    use core::num::ParseIntError;

    use cgp::core::error::error_type_provider;
    use cgp::extra::error::{DiscardDetail, RaiseFrom};
    use cgp::prelude::*;

    #[derive(Debug)]
    pub enum AppError {
        Number(ParseIntError),
        Message(String),
    }

    impl From<ParseIntError> for AppError {
        fn from(error: ParseIntError) -> Self {
            Self::Number(error)
        }
    }

    impl From<FormattedArguments<'_>> for AppError {
        fn from(message: FormattedArguments<'_>) -> Self {
            Self::Message(message.arguments.to_string())
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
            type @cgp.core.error.error_type_provider::Error = AppError;

            @cgp.core.error.raiser: RaiseFrom,
            @cgp.core.error.wrapper: DiscardDetail,
        }
    }

    use crate::reference::error_handling::example::ParsePort;

    #[test]
    fn each_source_becomes_its_variant() {
        assert!(matches!(App.parse_port("80a"), Err(AppError::Number(_))));
        assert!(matches!(App.parse_port(""), Err(AppError::Message(m)) if m == "no port given"));
    }
}
