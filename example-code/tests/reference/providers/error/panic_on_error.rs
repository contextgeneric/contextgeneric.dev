//! Code from `docs/reference/providers/error/panic_on_error.md` — `PanicOnError`.

pub mod example {
    use cgp::core::error::ErrorTypeProviderComponent;
    use cgp::extra::error::PanicOnError;
    use cgp::prelude::*;
    use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

    pub struct TestApp;

    delegate_components! {
        TestApp {
            namespace DefaultNamespace;

            @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
            @cgp.core.error.raiser: PanicOnError,
            @cgp.core.error.wrapper: RaiseAnyhowError,
        }
    }

    use crate::reference::error_handling::example::ParsePort;

    #[test]
    #[should_panic(expected = "ParseIntError { kind: InvalidDigit }")]
    fn a_raise_panics() {
        let _ = TestApp.parse_port("80a");
    }

    #[test]
    #[should_panic(expected = "no port given")]
    fn a_message_panics_with_its_text() {
        let _ = TestApp.parse_port("");
    }
}
