//! Code from `docs/reference/handlers/components/producer.md` — *`Producer`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{
        CanCompute, ComputerComponent, PipeHandlers, Producer, ProducerComponent, PromoteProducer,
    };
    use cgp::prelude::*;

    #[cgp_impl(new StationName)]
    impl<Code> Producer<Code> {
        type Output = String;

        fn produce(&self, _code: PhantomData<Code>, #[implicit] name: &str) -> String {
            name.to_owned()
        }
    }

    #[cgp_computer]
    pub fn title(name: String) -> String {
        format!("Weather at {name}")
    }

    #[derive(HasField)]
    pub struct Station {
        pub name: String,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.extra.handler.ProducerComponent: StationName,
            @cgp.extra.handler.ComputerComponent:
                PipeHandlers<Product![PromoteProducer<StationName>, Title]>,
        }
    }

    pub fn heading(station: &Station) -> String {
        station.compute(PhantomData::<()>, ())
    }

    #[test]
    fn the_chain_starts_with_the_name() {
        use cgp::extra::handler::CanProduce;

        let station = Station {
            name: "Oslo".to_owned(),
        };

        assert_eq!(heading(&station), "Weather at Oslo");
        assert_eq!(station.produce(PhantomData::<()>), "Oslo");
    }
}

/// ## Forms: a value that can fail.
pub mod forms {
    use cgp::extra::handler::{
        CanTryCompute, PipeHandlers, Producer, ProducerComponent, PromoteTryProducer,
        TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new Missing)]
    impl<Code> Producer<Code> {
        type Output = Result<u8, anyhow::Error>;

        fn produce(&self, _code: PhantomData<Code>) -> Result<u8, anyhow::Error> {
            Err(anyhow::anyhow!("missing"))
        }
    }

    #[cgp_computer]
    pub fn never(_input: u8) -> u8 {
        panic!("the step runs")
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                PipeHandlers<Product![PromoteTryProducer<Missing>, Never]>,
        }
    }

    #[test]
    fn the_later_step_does_not_run() {
        let error = App.try_compute(PhantomData::<()>, ()).unwrap_err();

        assert_eq!(error.to_string(), "missing");
    }
}
