//! Code from `docs/reference/handlers/components/computer_ref.md` — *`ComputerRef`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/components/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanComputeRef, ComputerRef, ComputerRefComponent};
    use cgp::prelude::*;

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

            @cgp.extra.handler.ComputerRefComponent: Average,
        }
    }

    pub fn average(readings: &Vec<f64>) -> f64 {
        App.compute_ref(PhantomData::<()>, readings.as_slice())
    }

    #[test]
    fn the_readings_stay() {
        let readings = vec![1.0, 2.0];

        assert_eq!(average(&readings), 1.5);
        assert_eq!(readings.len(), 2);
    }
}

/// ### From a `Computer`, and as one.
pub mod from_and_as_a_computer {
    use cgp::extra::handler::{
        CanCompute, CanComputeRef, Computer, ComputerComponent, ComputerRefComponent,
        PromoteComputer, PromoteRef,
    };
    use cgp::prelude::*;

    use super::example::Average;

    #[cgp_impl(new Count)]
    impl<'a, Code> Computer<Code, &'a [f64]> {
        type Output = usize;

        fn compute(&self, _code: PhantomData<Code>, readings: &'a [f64]) -> usize {
            readings.len()
        }
    }

    pub struct Counter;

    delegate_components! {
        Counter {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerRefComponent: PromoteComputer<Count>,
        }
    }

    #[cgp_computer]
    pub fn highest(readings: &[f64]) -> f64 {
        readings.iter().copied().fold(f64::MIN, f64::max)
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerRefComponent: Highest,
            @cgp.extra.handler.ComputerComponent: PromoteRef<Average>,
        }
    }

    #[test]
    fn each_direction_works() {
        assert_eq!(
            App.compute_ref(PhantomData::<()>, [1.0, 3.0].as_slice()),
            3.0
        );
        assert_eq!(App.compute(PhantomData::<()>, vec![1.0, 3.0]), 2.0);
        assert_eq!(
            Counter.compute_ref(PhantomData::<()>, [1.0, 3.0].as_slice()),
            2
        );
    }
}
