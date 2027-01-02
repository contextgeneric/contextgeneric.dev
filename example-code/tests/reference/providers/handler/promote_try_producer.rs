//! Code from `docs/reference/handlers/combinators/promote_try_producer.md` — *`PromoteTryProducer`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{
        CanTryCompute, PipeHandlers, Producer, ProducerComponent, PromoteTryProducer,
        TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new LastReading)]
    #[handle_error]
    impl<Code> Producer<Code> {
        type Output = Result<f64, Error>;

        fn produce(
            &self,
            _code: PhantomData<Code>,
            #[implicit] last: Option<f64>,
        ) -> Result<f64, Error> {
            last.ok_or_else(|| raise_error!("no reading yet"))
        }
    }

    #[cgp_computer]
    pub fn show_degrees(degrees: f64) -> String {
        format!("{degrees:.1}°")
    }

    #[derive(HasField)]
    pub struct Station {
        pub last: Option<f64>,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                PipeHandlers<Product![PromoteTryProducer<LastReading>, ShowDegrees]>,
        }
    }

    pub fn display(station: &Station) -> Result<String, anyhow::Error> {
        station.try_compute(PhantomData::<()>, ())
    }

    #[test]
    fn the_chain_ends_without_a_reading() {
        assert_eq!(display(&Station { last: Some(21.5) }).unwrap(), "21.5°");
        assert_eq!(
            display(&Station { last: None }).unwrap_err().to_string(),
            "no reading yet"
        );
    }
}

/// ## Forms: every entry, for any input.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputerComponent, AsyncComputerRefComponent, CanCompute, CanHandle,
        ComputerComponent, ComputerRefComponent, HandlerComponent, HandlerRefComponent,
        PromoteTryProducer, TryComputerComponent, TryComputerRefComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::LastReading;

    #[derive(HasField)]
    pub struct App {
        pub last: Option<f64>,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: PromoteTryProducer<LastReading>,
            @cgp.extra.handler.TryComputerComponent: PromoteTryProducer<LastReading>,
            @cgp.extra.handler.AsyncComputerComponent: PromoteTryProducer<LastReading>,
            @cgp.extra.handler.HandlerComponent: PromoteTryProducer<LastReading>,
            @cgp.extra.handler.ComputerRefComponent: PromoteTryProducer<LastReading>,
            @cgp.extra.handler.TryComputerRefComponent: PromoteTryProducer<LastReading>,
            @cgp.extra.handler.AsyncComputerRefComponent: PromoteTryProducer<LastReading>,
            @cgp.extra.handler.HandlerRefComponent: PromoteTryProducer<LastReading>,
        }
    }

    check_components! {
        App {
            [ComputerComponent, TryComputerComponent, AsyncComputerComponent, HandlerComponent]: [((), ()), ((), String)],
            [ComputerRefComponent, TryComputerRefComponent, AsyncComputerRefComponent, HandlerRefComponent]: ((), str),
        }
    }

    #[tokio::test]
    async fn the_err_is_a_failure_where_one_is_allowed() {
        let app = App { last: None };

        assert!(app.compute(PhantomData::<()>, ()).is_err());
        assert_eq!(
            app.handle(PhantomData::<()>, ())
                .await
                .unwrap_err()
                .to_string(),
            "no reading yet"
        );
    }
}
