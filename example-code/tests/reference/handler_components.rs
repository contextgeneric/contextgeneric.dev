//! Code from `docs/reference/handlers/components/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/components/`.

/// ## Example.
pub mod example {
    use cgp::extra::handler::{
        CanCompute, CanHandle, Computer, ComputerComponent, HandlerComponent, PromoteComputer,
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
            @cgp.extra.handler.HandlerComponent: PromoteComputer<Calibrate>,
        }
    }

    #[tokio::test]
    async fn the_station_corrects_the_reading() {
        let station = Station { offset: 0.5 };

        assert_eq!(station.compute(PhantomData::<()>, 21.5), 22.0);
        assert_eq!(station.handle(PhantomData::<()>, 21.5).await.unwrap(), 22.0);
    }
}

/// ## One provider for several components: each row of the table.
pub mod one_provider_for_several_components {
    use cgp::extra::handler::*;
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new Halve)]
    impl<Code> Computer<Code, u8> {
        type Output = Result<u8, anyhow::Error>;

        fn compute(&self, _code: PhantomData<Code>, input: u8) -> Result<u8, anyhow::Error> {
            anyhow::ensure!(input % 2 == 0, "odd");
            Ok(input / 2)
        }
    }

    #[cgp_impl(new Later)]
    impl<Code> AsyncComputer<Code, u8> {
        type Output = u8;

        async fn compute_async(&self, _code: PhantomData<Code>, input: u8) -> u8 {
            input
        }
    }

    #[cgp_impl(new Check)]
    #[use_type(HasErrorType.Error)]
    impl<Code> TryComputer<Code, u8> {
        type Output = u8;

        fn try_compute(&self, _code: PhantomData<Code>, input: u8) -> Result<u8, Error> {
            Ok(input)
        }
    }

    #[cgp_impl(new One)]
    impl<Code> Producer<Code> {
        type Output = u8;

        fn produce(&self, _code: PhantomData<Code>) -> u8 {
            1
        }
    }

    #[cgp_impl(new Length)]
    impl<Code> ComputerRef<Code, str> {
        type Output = usize;

        fn compute_ref(&self, _code: PhantomData<Code>, input: &str) -> usize {
            input.len()
        }
    }

    pub struct Halved;
    pub struct Waited;
    pub struct Checked;
    pub struct Constant;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent.Halved: PromoteTryComputer<Halve>,
            @cgp.extra.handler.HandlerComponent.Halved: PromoteTryComputer<Halve>,
            @cgp.extra.handler.HandlerComponent.Waited: PromoteAsyncComputer<Later>,
            @cgp.extra.handler.HandlerComponent.Checked: PromoteAsync<Check>,
            @cgp.extra.handler.HandlerComponent.Constant: PromoteProducer<One>,
            @cgp.extra.handler.HandlerRefComponent.Constant: PromoteProducer<One>,
            @cgp.extra.handler.ComputerComponent: PromoteRef<Length>,
        }
    }

    check_components! {
        App {
            TryComputerComponent: (Halved, u8),
            HandlerComponent: [(Halved, u8), (Waited, u8), (Checked, u8), (Constant, u8)],
            HandlerRefComponent: (Constant, str),
            ComputerComponent: ((), String),
        }
    }

    #[tokio::test]
    async fn an_err_is_a_failure() {
        assert!(App.try_compute(PhantomData::<Halved>, 3).is_err());
        assert!(App.handle(PhantomData::<Halved>, 3).await.is_err());
        assert_eq!(App.handle(PhantomData::<Halved>, 4).await.unwrap(), 2);
        assert_eq!(App.handle(PhantomData::<Constant>, 4).await.unwrap(), 1);
    }
}

/// ## Several computations.
pub mod several_computations {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    pub struct Fahrenheit;
    pub struct Kelvin;

    #[cgp_computer]
    pub fn to_fahrenheit(celsius: f64) -> f64 {
        celsius * 1.8 + 32.0
    }

    #[cgp_computer]
    pub fn to_kelvin(celsius: f64) -> f64 {
        celsius + 273.15
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.Fahrenheit: ToFahrenheit,
            @cgp.extra.handler.ComputerComponent.Kelvin: ToKelvin,
        }
    }

    #[test]
    fn the_code_chooses() {
        assert_eq!(App.compute(PhantomData::<Kelvin>, 21.5), 294.65);
        assert_eq!(App.compute(PhantomData::<Fahrenheit>, 0.0), 32.0);
    }
}

/// ## Several computations: the input in the path.
pub mod the_input_in_the_path {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    use super::several_computations::{Kelvin, ToFahrenheit, ToKelvin};

    #[cgp_computer]
    pub fn negate(value: i64) -> i64 {
        -value
    }

    pub struct ByBoth;

    delegate_components! {
        ByBoth {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.Kelvin.f64: ToKelvin,
            @cgp.extra.handler.ComputerComponent.Kelvin.i64: Negate,
        }
    }

    pub struct ByInput;

    delegate_components! {
        ByInput {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.<Code> Code.f64: ToFahrenheit,
            @cgp.extra.handler.ComputerComponent.<Code> Code.i64: Negate,
        }
    }

    #[test]
    fn the_input_chooses() {
        assert_eq!(ByBoth.compute(PhantomData::<Kelvin>, 0.0), 273.15);
        assert_eq!(ByBoth.compute(PhantomData::<Kelvin>, 1), -1);
        assert_eq!(ByInput.compute(PhantomData::<Kelvin>, 0.0), 32.0);
        assert_eq!(ByInput.compute(PhantomData::<()>, 1), -1);
    }
}

/// ## Rules for the group: a table without the namespace.
pub mod rules_for_the_group {
    use cgp::extra::handler::ComputerComponent;
    use cgp::prelude::*;

    use super::example::Calibrate;

    #[derive(HasField)]
    pub struct Plain {
        pub offset: f64,
    }

    delegate_components! {
        Plain {
            ComputerComponent: Calibrate,
        }
    }

    check_components! {
        Plain {
            ComputerComponent: ((), f64),
        }
    }
}
