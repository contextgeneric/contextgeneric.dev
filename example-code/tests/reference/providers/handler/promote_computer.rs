//! Code from `docs/reference/handlers/combinators/promote_computer.md` — *`PromoteComputer`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{
        Computer, ComputerComponent, HandlerComponent, PromoteComputer, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new Calibrate)]
    impl<Code> Computer<Code, f64> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
            celsius + offset
        }
    }

    #[derive(HasField)]
    pub struct Station {
        pub offset: f64,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: Calibrate,
            @cgp.extra.handler.[TryComputerComponent, HandlerComponent]: PromoteComputer<Calibrate>,
        }
    }

    check_components! {
        Station {
            [ComputerComponent, TryComputerComponent, HandlerComponent]: ((), f64),
        }
    }

    #[tokio::test]
    async fn each_method_runs_the_step() {
        use cgp::extra::handler::{CanCompute, CanHandle, CanTryCompute};

        let station = Station { offset: 0.5 };
        let code = PhantomData::<()>;

        assert_eq!(station.compute(code, 21.5), 22.0);
        assert_eq!(station.try_compute(code, 21.5).unwrap(), 22.0);
        assert_eq!(station.handle(code, 21.5).await.unwrap(), 22.0);
    }
}

/// ## Forms: every entry of the bundle.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputerComponent, AsyncComputerRefComponent, Computer, ComputerComponent,
        ComputerRefComponent, HandlerRefComponent, PromoteComputer, TryComputerRefComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::Calibrate;

    #[cgp_impl(new Highest)]
    impl<'a, Code> Computer<Code, &'a [f64]> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Code>, readings: &'a [f64]) -> f64 {
            readings.iter().copied().fold(f64::MIN, f64::max)
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub offset: f64,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.AsyncComputerComponent: PromoteComputer<Calibrate>,
            @cgp.extra.handler.ComputerRefComponent: PromoteComputer<Highest>,
            @cgp.extra.handler.TryComputerRefComponent: PromoteComputer<Highest>,
            @cgp.extra.handler.AsyncComputerRefComponent: PromoteComputer<Highest>,
            @cgp.extra.handler.HandlerRefComponent: PromoteComputer<Highest>,
        }
    }

    check_components! {
        App {
            AsyncComputerComponent: ((), f64),
            [ComputerRefComponent, TryComputerRefComponent, AsyncComputerRefComponent, HandlerRefComponent]: ((), [f64]),
        }
    }
}

/// ## Forms: a provider with a table of its own.
pub mod a_table_of_its_own {
    use cgp::extra::handler::{
        CanHandle, Computer, ComputerComponent, HandlerComponent, PromoteComputer,
        TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new Calibrate)]
    impl<Code> Computer<Code, f64> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
            celsius + offset
        }
    }

    delegate_components! {
        Calibrate {
            [TryComputerComponent, HandlerComponent]: PromoteComputer<Calibrate>,
        }
    }

    #[derive(HasField)]
    pub struct App {
        pub offset: f64,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerComponent: Calibrate,
        }
    }

    #[tokio::test]
    async fn the_name_alone_serves() {
        assert_eq!(
            App { offset: 0.5 }
                .handle(PhantomData::<()>, 21.5)
                .await
                .unwrap(),
            22.0
        );
    }
}
