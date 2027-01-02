//! Code from `docs/reference/handlers/combinators/promote_producer.md` — *`PromoteProducer`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{
        CanCompute, ComputerComponent, PipeHandlers, Producer, ProducerComponent, PromoteProducer,
    };
    use cgp::prelude::*;

    #[cgp_impl(new Altitude)]
    impl<Code> Producer<Code> {
        type Output = f64;

        fn produce(&self, _code: PhantomData<Code>, #[implicit] altitude: f64) -> f64 {
            altitude
        }
    }

    #[cgp_computer]
    pub fn show_feet(metres: f64) -> String {
        format!("{:.0} ft", metres * 3.28084)
    }

    #[derive(HasField)]
    pub struct Station {
        pub altitude: f64,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeHandlers<Product![PromoteProducer<Altitude>, ShowFeet]>,
        }
    }

    pub fn altitude(station: &Station) -> String {
        station.compute(PhantomData::<()>, ())
    }

    #[test]
    fn the_chain_starts_with_the_field() {
        assert_eq!(altitude(&Station { altitude: 100.0 }), "328 ft");
    }
}

/// ## Forms: every entry, for any input.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputerComponent, AsyncComputerRefComponent, ComputerComponent, ComputerRefComponent,
        HandlerComponent, HandlerRefComponent, PromoteProducer, TryComputerComponent,
        TryComputerRefComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::Altitude;

    #[derive(HasField)]
    pub struct App {
        pub altitude: f64,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: PromoteProducer<Altitude>,
            @cgp.extra.handler.TryComputerComponent: PromoteProducer<Altitude>,
            @cgp.extra.handler.AsyncComputerComponent: PromoteProducer<Altitude>,
            @cgp.extra.handler.HandlerComponent: PromoteProducer<Altitude>,
            @cgp.extra.handler.ComputerRefComponent: PromoteProducer<Altitude>,
            @cgp.extra.handler.TryComputerRefComponent: PromoteProducer<Altitude>,
            @cgp.extra.handler.AsyncComputerRefComponent: PromoteProducer<Altitude>,
            @cgp.extra.handler.HandlerRefComponent: PromoteProducer<Altitude>,
        }
    }

    check_components! {
        App {
            [ComputerComponent, TryComputerComponent, AsyncComputerComponent, HandlerComponent]: [((), ()), ((), String)],
            [ComputerRefComponent, TryComputerRefComponent, AsyncComputerRefComponent, HandlerRefComponent]: ((), str),
        }
    }
}

/// ## Forms: a `Result` is an ordinary value.
pub mod a_result {
    use cgp::extra::handler::{CanTryCompute, PromoteProducer, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::super::promote_try_producer::example::LastReading;

    #[derive(HasField)]
    pub struct App {
        pub last: Option<f64>,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: PromoteProducer<LastReading>,
        }
    }

    #[test]
    fn the_err_is_a_success() {
        assert!(
            App { last: None }
                .try_compute(PhantomData::<()>, ())
                .unwrap()
                .is_err()
        );
    }
}
