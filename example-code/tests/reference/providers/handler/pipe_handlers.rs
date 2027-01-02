//! Code from `docs/reference/handlers/combinators/pipe_handlers.md` — *`PipeHandlers`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 1.8 + 32.0
    }

    #[cgp_computer]
    pub fn show_degrees(degrees: f64) -> String {
        format!("{degrees:.1}°")
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![ToFahrenheit, ShowDegrees]>,
        }
    }

    pub fn display(celsius: f64) -> String {
        App.compute(PhantomData::<()>, celsius)
    }

    #[test]
    fn the_steps_run_in_order() {
        assert_eq!(display(21.5), "70.7°");
    }
}

/// ## Forms: each kind of chain, a single step, and a chain as a step.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputerComponent, CanCompute, CanTryCompute, ComputerComponent, ComputerRef,
        ComputerRefComponent, HandlerComponent, PipeHandlers, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::{ShowDegrees, ToFahrenheit};

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![ToFahrenheit, ShowDegrees]>,
            @cgp.extra.handler.TryComputerComponent: PipeHandlers<Product![ToFahrenheit, ShowDegrees]>,
            @cgp.extra.handler.AsyncComputerComponent: PipeHandlers<Product![ToFahrenheit, ShowDegrees]>,
            @cgp.extra.handler.HandlerComponent: PipeHandlers<Product![ToFahrenheit, ShowDegrees]>,
        }
    }

    check_components! {
        App {
            [ComputerComponent, TryComputerComponent, AsyncComputerComponent, HandlerComponent]: ((), f64),
        }
    }

    #[cgp_impl(new Length)]
    impl<Code> ComputerRef<Code, str> {
        type Output = usize;

        fn compute_ref(&self, _code: PhantomData<Code>, text: &str) -> usize {
            text.len()
        }
    }

    #[cgp_computer]
    pub fn refuse(_celsius: f64) -> Result<f64, anyhow::Error> {
        Err(anyhow::anyhow!("refused"))
    }

    #[cgp_computer]
    pub fn never(_celsius: f64) -> f64 {
        panic!("the step runs")
    }

    pub type Convert = PipeHandlers<Product![ToFahrenheit, ToFahrenheit]>;

    pub struct Other;

    delegate_components! {
        Other {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerRefComponent: PipeHandlers<Product![Length]>,
            @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![Convert, ShowDegrees]>,
            @cgp.extra.handler.TryComputerComponent: PipeHandlers<Product![Refuse, Never]>,
        }
    }

    check_components! {
        Other {
            ComputerRefComponent: ((), str),
        }
    }

    #[test]
    fn a_chain_can_be_a_step() {
        assert_eq!(Other.compute(PhantomData::<()>, 0.0), "89.6°");
    }

    #[test]
    fn the_first_error_ends_the_chain() {
        assert_eq!(
            Other
                .try_compute(PhantomData::<()>, 0.0)
                .unwrap_err()
                .to_string(),
            "refused"
        );
    }
}

/// ### A chain with a name.
pub mod a_chain_with_a_name {
    use cgp::extra::handler::{CanTryCompute, PipeHandlers, ReturnInput, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::{ShowDegrees, ToFahrenheit};

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

    pub type Display<Convert> = PipeHandlers<Product![ParseCelsius, Convert, ShowDegrees]>;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: Display<ToFahrenheit>,
        }
    }

    pub struct Celsius;

    delegate_components! {
        Celsius {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: Display<ReturnInput>,
        }
    }

    #[test]
    fn each_application_has_its_chain() {
        assert_eq!(
            App.try_compute(PhantomData::<()>, "0".to_owned()).unwrap(),
            "32.0°"
        );
        assert_eq!(
            Celsius
                .try_compute(PhantomData::<()>, "0".to_owned())
                .unwrap(),
            "0.0°"
        );
    }
}

/// ### A value at the start, and in a later place.
pub mod a_value_at_the_start {
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
    use cgp::prelude::*;

    use super::example::ShowDegrees;

    pub struct First;
    pub struct Later;

    #[cgp_producer]
    pub fn freezing_point() -> f64 {
        0.0
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.First: PipeHandlers<Product![FreezingPoint, ShowDegrees]>,
            @cgp.extra.handler.ComputerComponent.Later:
                PipeHandlers<Product![super::example::ToFahrenheit, FreezingPoint, ShowDegrees]>,
        }
    }

    #[test]
    fn the_value_replaces_the_input() {
        assert_eq!(App.compute(PhantomData::<First>, ()), "0.0°");
        assert_eq!(App.compute(PhantomData::<Later>, 21.5), "0.0°");
    }
}

/// ### A borrowed input.
pub mod a_borrowed_input {
    use cgp::prelude::*;

    use super::example::ShowDegrees;

    use cgp::extra::handler::{CanComputeRef, ComputerRefComponent, PipeHandlers, PromoteRef};

    #[cgp_computer]
    pub fn mean(readings: &[f64]) -> f64 {
        readings.iter().sum::<f64>() / readings.len() as f64
    }

    pub struct Archive;

    delegate_components! {
        Archive {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerRefComponent:
                PromoteRef<PipeHandlers<Product![Mean, ShowDegrees]>>,
        }
    }

    #[test]
    fn the_readings_stay() {
        let readings = vec![1.0, 2.0];

        assert_eq!(
            Archive.compute_ref(PhantomData::<()>, readings.as_slice()),
            "1.5°"
        );
        assert_eq!(readings.len(), 2);
    }
}

/// ## Expansion: the nest for a list of three.
pub mod expansion {
    use cgp::core::component::DelegateComponent;
    use cgp::extra::handler::{ComposeHandlers, HandlerComponent, PipeHandlers};
    use cgp::prelude::*;

    use super::example::{ShowDegrees, ToFahrenheit};

    pub trait Same<T> {}

    impl<T> Same<T> for T {}

    pub const fn same<A: Same<B>, B>() {}

    const _: () = same::<
        <PipeHandlers<Product![ToFahrenheit, ToFahrenheit, ShowDegrees]> as DelegateComponent<
            HandlerComponent,
        >>::Delegate,
        ComposeHandlers<ToFahrenheit, ComposeHandlers<ToFahrenheit, ShowDegrees>>,
    >();
}
