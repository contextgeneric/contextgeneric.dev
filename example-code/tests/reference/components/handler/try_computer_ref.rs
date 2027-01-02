//! Code from `docs/reference/handlers/components/try_computer_ref.md` — *`TryComputerRef`*.

/// The example at the top of the page.
pub mod example {
    use core::num::ParseFloatError;

    use cgp::extra::handler::{
        CanTryComputeRef, PromoteRef, TryComputerComponent, TryComputerRef, TryComputerRefComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new ParseCelsius)]
    #[handle_error]
    impl<Code> TryComputerRef<Code, str> {
        type Output = f64;

        fn try_compute_ref(&self, _code: PhantomData<Code>, text: &str) -> Result<f64, Error> {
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
            @cgp.extra.handler.TryComputerRefComponent: ParseCelsius,
            @cgp.extra.handler.TryComputerComponent: PromoteRef<ParseCelsius>,
        }
    }

    pub fn parse(text: &str) -> Result<f64, anyhow::Error> {
        App.try_compute_ref(PhantomData::<()>, text)
    }

    #[test]
    fn both_components_parse() {
        use cgp::extra::handler::CanTryCompute;

        assert_eq!(parse(" 21.5").unwrap(), 21.5);
        assert!(parse("warm").is_err());
        assert_eq!(
            App.try_compute(PhantomData::<()>, "1".to_owned()).unwrap(),
            1.0
        );
    }
}
