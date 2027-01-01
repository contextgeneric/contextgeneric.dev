//! Code from `docs/reference/handlers/components/try_computer.md` — *`TryComputer`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/components/`.

/// The example at the top of the page.
pub mod example {
    use core::num::ParseFloatError;

    use cgp::extra::handler::{CanTryCompute, TryComputer, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new ParseCelsius)]
    #[handle_error]
    impl<Code> TryComputer<Code, String> {
        type Output = f64;

        fn try_compute(&self, _code: PhantomData<Code>, text: String) -> Result<f64, Error> {
            text.trim()
                .parse::<f64>()
                .raise_and_wrap_error::<ParseFloatError>("invalid reading {text:?}")
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: ParseCelsius,
        }
    }

    pub fn parse(text: String) -> Result<f64, anyhow::Error> {
        App.try_compute(PhantomData::<()>, text)
    }

    #[test]
    fn the_error_has_the_text() {
        assert_eq!(parse(" 21.5".to_owned()).unwrap(), 21.5);

        let error = parse("warm".to_owned()).unwrap_err();

        assert_eq!(
            format!("{error:#}"),
            "invalid reading \"warm\": invalid float literal"
        );
    }
}
