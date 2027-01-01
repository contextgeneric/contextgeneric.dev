//! Code from `docs/reference/handlers/combinators/promote_try_computer.md` — *`PromoteTryComputer`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{
        CanCompute, CanTryCompute, Computer, ComputerComponent, PromoteTryComputer,
        TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new CheckRange)]
    #[handle_error]
    impl<Code> Computer<Code, f64> {
        type Output = Result<f64, Error>;

        fn compute(
            &self,
            _code: PhantomData<Code>,
            celsius: f64,
            #[implicit] highest: f64,
        ) -> Result<f64, Error> {
            if celsius > highest {
                return Err(raise_error!("{celsius}° is above {highest}°"));
            }

            Ok(celsius)
        }
    }

    #[derive(HasField)]
    pub struct Station {
        pub highest: f64,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: CheckRange,
            @cgp.extra.handler.TryComputerComponent: PromoteTryComputer<CheckRange>,
        }
    }

    #[test]
    fn an_err_is_the_failure() {
        let station = Station { highest: 60.0 };
        let code = PhantomData::<()>;

        assert_eq!(station.compute(code, 21.5).unwrap(), 21.5);
        assert!(station.compute(code, 70.0).is_err());
        assert_eq!(
            station.try_compute(code, 70.0).unwrap_err().to_string(),
            "70° is above 60°"
        );
    }
}

/// ## Forms: the other entries, and `PromoteComputer` in its place.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputerComponent, CanComputeAsync, CanHandle, CanTryCompute, HandlerComponent,
        PromoteComputer, PromoteTryComputer, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::CheckRange;

    #[derive(HasField)]
    pub struct App {
        pub highest: f64,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.AsyncComputerComponent: PromoteTryComputer<CheckRange>,
            @cgp.extra.handler.HandlerComponent: PromoteTryComputer<CheckRange>,
            @cgp.extra.handler.TryComputerComponent: PromoteComputer<CheckRange>,
        }
    }

    #[tokio::test]
    async fn the_result_is_an_output_or_a_failure() {
        let app = App { highest: 60.0 };

        assert!(app.compute_async(PhantomData::<()>, 70.0).await.is_err());
        assert!(app.handle(PhantomData::<()>, 70.0).await.is_err());
        assert!(app.try_compute(PhantomData::<()>, 70.0).unwrap().is_err());
    }
}
