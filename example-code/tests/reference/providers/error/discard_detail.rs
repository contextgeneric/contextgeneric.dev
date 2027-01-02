//! Code from `docs/reference/providers/error/discard_detail.md` — `DiscardDetail`.

pub mod example {
    use cgp::core::error::{ErrorTypeProviderComponent, ErrorWrapperComponent};
    use cgp::extra::error::DiscardDetail;
    use cgp::prelude::*;
    use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
            @cgp.core.error.raiser: RaiseAnyhowError,
            @cgp.core.error.wrapper: DiscardDetail,
        }
    }

    use crate::reference::error_handling::example::ParsePort;

    check_components! {
        App {
            ErrorWrapperComponent: [String, FormattedArguments<'static>],
        }
    }

    #[test]
    fn the_detail_is_dropped() {
        assert_eq!(
            format!("{:#}", App.parse_port("80a").unwrap_err()),
            "invalid digit found in string"
        );
    }
}
