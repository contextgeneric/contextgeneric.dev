//! Code from `docs/reference/handlers/combinators/try_promote.md` — *`TryPromote`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use core::num::ParseFloatError;

    use cgp::extra::handler::{
        CanCompute, ComputerComponent, PipeHandlers, TryComputer, TryComputerComponent, TryPromote,
    };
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

    #[cgp_computer]
    pub fn show_reading(reading: Result<f64, anyhow::Error>) -> String {
        match reading {
            Ok(celsius) => format!("{celsius:.1}°"),
            Err(error) => format!("no reading ({error})"),
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent:
                PipeHandlers<Product![TryPromote<ParseCelsius>, ShowReading]>,
        }
    }

    pub fn display(text: String) -> String {
        App.compute(PhantomData::<()>, text)
    }

    #[test]
    fn the_next_step_gets_the_error() {
        assert_eq!(display("21.5".to_owned()), "21.5°");
        assert_eq!(
            display("warm".to_owned()),
            "no reading (invalid reading \"warm\")"
        );
    }
}

/// A function needs no `TryPromote` in the chain of a `Computer`.
pub mod a_function {
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
    use cgp::prelude::*;

    use super::example::ShowReading;

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![ParseCelsius, ShowReading]>,
        }
    }

    #[test]
    fn the_next_step_gets_the_error() {
        assert_eq!(
            App.compute(PhantomData::<()>, "warm".to_owned()),
            "no reading (invalid float literal)"
        );
    }
}

/// ## Forms: the other rows of the table.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputer, AsyncComputerComponent, CanComputeAsync, CanHandle, CanTryCompute, Computer,
        ComputerComponent, Handler, HandlerComponent, TryComputerComponent, TryPromote,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new Refuse)]
    #[handle_error]
    impl<Code> Computer<Code, f64> {
        type Output = Result<f64, Error>;

        fn compute(&self, _code: PhantomData<Code>, _celsius: f64) -> Result<f64, Error> {
            Err(raise_error!("refused"))
        }
    }

    #[cgp_impl(new RefuseLater)]
    #[handle_error]
    impl<Code> AsyncComputer<Code, f64> {
        type Output = Result<f64, Error>;

        async fn compute_async(
            &self,
            _code: PhantomData<Code>,
            _celsius: f64,
        ) -> Result<f64, Error> {
            Err(raise_error!("refused"))
        }
    }

    #[cgp_impl(new Fail)]
    #[handle_error]
    impl<Code> Handler<Code, f64> {
        type Output = f64;

        async fn handle(&self, _tag: PhantomData<Code>, _celsius: f64) -> Result<f64, Error> {
            Err(raise_error!("failed"))
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: TryPromote<Refuse>,
            @cgp.extra.handler.HandlerComponent: TryPromote<RefuseLater>,
            @cgp.extra.handler.AsyncComputerComponent: TryPromote<Fail>,
        }
    }

    #[tokio::test]
    async fn each_row_serves() {
        assert_eq!(
            App.try_compute(PhantomData::<()>, 1.0)
                .unwrap_err()
                .to_string(),
            "refused"
        );
        assert_eq!(
            App.handle(PhantomData::<()>, 1.0)
                .await
                .unwrap_err()
                .to_string(),
            "refused"
        );
        assert_eq!(
            App.compute_async(PhantomData::<()>, 1.0)
                .await
                .unwrap_err()
                .to_string(),
            "failed"
        );
    }
}
