//! Code from `docs/reference/handlers/combinators/promote.md` — *`Promote`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{
        CanTryCompute, Computer, ComputerComponent, PipeHandlers, Promote, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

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
            @cgp.extra.handler.TryComputerComponent:
                PipeHandlers<Product![ParseCelsius, Promote<Calibrate>]>,
        }
    }

    pub fn correct(station: &Station, text: String) -> Result<f64, anyhow::Error> {
        station.try_compute(PhantomData::<()>, text)
    }

    #[test]
    fn the_reading_is_corrected() {
        let station = Station { offset: 0.5 };

        assert_eq!(correct(&station, "21.5".to_owned()).unwrap(), 22.0);
        assert!(correct(&station, "warm".to_owned()).is_err());
    }
}

/// ## Forms: each row of the table, a whole chain, and a `Result`.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputer, AsyncComputerComponent, CanCompute, CanHandle, CanTryCompute,
        ComputerComponent, HandlerComponent, PipeHandlers, Producer, ProducerComponent, Promote,
        PromoteAsync, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::Calibrate;

    #[cgp_impl(new Later)]
    impl<Code> AsyncComputer<Code, f64> {
        type Output = f64;

        async fn compute_async(&self, _code: PhantomData<Code>, celsius: f64) -> f64 {
            celsius
        }
    }

    #[cgp_impl(new Zero)]
    impl<Code> Producer<Code> {
        type Output = f64;

        fn produce(&self, _code: PhantomData<Code>) -> f64 {
            0.0
        }
    }

    #[cgp_computer]
    pub fn refuse(_celsius: f64) -> Result<f64, anyhow::Error> {
        Err(anyhow::anyhow!("refused"))
    }

    pub struct Waited;
    pub struct Twice;
    pub struct Chain;
    pub struct Refused;

    #[derive(HasField)]
    pub struct App {
        pub offset: f64,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerComponent.Waited: Promote<Later>,
            @cgp.extra.handler.HandlerComponent.Twice: PromoteAsync<Promote<Calibrate>>,
            @cgp.extra.handler.ComputerComponent: Promote<Zero>,
            @cgp.extra.handler.TryComputerComponent.Chain:
                Promote<PipeHandlers<Product![Calibrate, Calibrate]>>,
            @cgp.extra.handler.TryComputerComponent.Refused: Promote<Refuse>,
        }
    }

    #[tokio::test]
    async fn each_form_serves() {
        let app = App { offset: 0.5 };

        assert_eq!(app.handle(PhantomData::<Waited>, 1.0).await.unwrap(), 1.0);
        assert_eq!(app.handle(PhantomData::<Twice>, 1.0).await.unwrap(), 1.5);
        assert_eq!(app.compute(PhantomData::<()>, "any"), 0.0);
        assert_eq!(app.try_compute(PhantomData::<Chain>, 1.0).unwrap(), 2.0);
        assert!(
            app.try_compute(PhantomData::<Refused>, 1.0)
                .unwrap()
                .is_err()
        );
    }
}
