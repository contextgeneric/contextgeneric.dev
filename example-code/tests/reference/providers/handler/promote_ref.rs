//! Code from `docs/reference/handlers/combinators/promote_ref.md` — *`PromoteRef`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{
        CanCompute, ComputerComponent, ComputerRef, ComputerRefComponent, PipeHandlers, PromoteRef,
    };
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn split_readings(text: String) -> Vec<f64> {
        text.split_whitespace()
            .filter_map(|word| word.parse().ok())
            .collect()
    }

    #[cgp_impl(new Average)]
    impl<Code> ComputerRef<Code, [f64]> {
        type Output = f64;

        fn compute_ref(&self, _code: PhantomData<Code>, readings: &[f64]) -> f64 {
            readings.iter().sum::<f64>() / readings.len() as f64
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeHandlers<Product![SplitReadings, PromoteRef<Average>]>,
        }
    }

    pub fn average(text: String) -> f64 {
        App.compute(PhantomData::<()>, text)
    }

    #[test]
    fn the_readings_are_split_and_averaged() {
        assert_eq!(average("1.0 2.0".to_owned()), 1.5);
    }
}

/// ### To an owned input: each row of the table, and the inputs.
pub mod to_an_owned_input {
    use std::sync::Arc;

    use cgp::extra::handler::*;
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new Length)]
    impl<Code> ComputerRef<Code, str> {
        type Output = usize;

        fn compute_ref(&self, _code: PhantomData<Code>, text: &str) -> usize {
            text.len()
        }
    }

    #[cgp_impl(new TryLength)]
    #[use_type(HasErrorType.Error)]
    impl<Code> TryComputerRef<Code, str> {
        type Output = usize;

        fn try_compute_ref(&self, _code: PhantomData<Code>, text: &str) -> Result<usize, Error> {
            Ok(text.len())
        }
    }

    #[cgp_impl(new AsyncLength)]
    impl<Code> AsyncComputerRef<Code, str> {
        type Output = usize;

        async fn compute_async_ref(&self, _code: PhantomData<Code>, text: &str) -> usize {
            text.len()
        }
    }

    #[cgp_impl(new HandleLength)]
    #[use_type(HasErrorType.Error)]
    impl<Code> HandlerRef<Code, str> {
        type Output = usize;

        async fn handle_ref(&self, _code: PhantomData<Code>, text: &str) -> Result<usize, Error> {
            Ok(text.len())
        }
    }

    pub struct Bundled;

    pub struct Waited;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: PromoteRef<Length>,
            @cgp.extra.handler.TryComputerComponent: PromoteRef<TryLength>,
            @cgp.extra.handler.AsyncComputerComponent: PromoteRef<AsyncLength>,
            @cgp.extra.handler.HandlerComponent.Bundled: PromoteComputer<PromoteRef<Length>>,
            @cgp.extra.handler.HandlerComponent.Waited: PromoteRef<HandleLength>,
        }
    }

    check_components! {
        App {
            ComputerComponent: [((), String), ((), Box<str>), ((), Arc<str>)],
            ComputerComponent: <'a> ((), &'a str),
            [TryComputerComponent, AsyncComputerComponent]: ((), String),
            HandlerComponent: [(Bundled, String), (Waited, String)],
        }
    }
}

/// ### To a borrowed input.
pub mod to_a_borrowed_input {
    use cgp::extra::handler::{
        CanComputeRef, Computer, ComputerComponent, ComputerRefComponent, PromoteRef,
    };
    use cgp::prelude::*;

    #[cgp_impl(new Highest)]
    impl<'a, Code> Computer<Code, &'a [f64]> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Code>, readings: &'a [f64]) -> f64 {
            readings.iter().copied().fold(f64::MIN, f64::max)
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerRefComponent: PromoteRef<Highest>,
        }
    }

    #[test]
    fn the_borrow_is_the_input() {
        assert_eq!(
            App.compute_ref(PhantomData::<()>, [1.0, 2.0].as_slice()),
            2.0
        );
    }
}
