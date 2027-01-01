//! Code from `docs/reference/handlers/components/cgp_producer.md` — *`#[cgp_producer]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
    use cgp::prelude::*;

    #[cgp_producer]
    pub fn freezing_point() -> f64 {
        0.0
    }

    #[cgp_computer]
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 1.8 + 32.0
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeHandlers<Product![FreezingPoint, ToFahrenheit]>,
        }
    }

    pub fn frost() -> f64 {
        App.compute(PhantomData::<()>, ())
    }

    #[test]
    fn the_chain_needs_no_input() {
        assert_eq!(frost(), 32.0);
    }
}

/// ## Forms: a name, any input, and a `Result`.
pub mod forms {
    use cgp::extra::handler::{CanHandleRef, CanProduce, CanTryCompute};
    use cgp::extra::handler::{HandlerRefComponent, ProducerComponent, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_producer(Zero)]
    pub fn nothing() -> u8 {
        0
    }

    #[cgp_producer]
    pub fn missing() -> Result<u8, anyhow::Error> {
        Err(anyhow::anyhow!("missing"))
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ProducerComponent: Zero,
            @cgp.extra.handler.HandlerRefComponent: Zero,
            @cgp.extra.handler.TryComputerComponent: Missing,
        }
    }

    #[tokio::test]
    async fn any_input_is_ignored() {
        assert_eq!(App.produce(PhantomData::<()>), 0);
        assert_eq!(App.handle_ref(PhantomData::<()>, "any").await.unwrap(), 0);
        assert!(App.try_compute(PhantomData::<()>, 1).is_err());
    }
}
