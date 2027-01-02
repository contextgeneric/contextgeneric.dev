//! Code from `docs/reference/handlers/components/cgp_computer.md` — *`#[cgp_computer]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn mean(low: f64, high: f64) -> f64 {
        (low + high) / 2.0
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: Mean,
        }
    }

    pub fn daily_mean(low: f64, high: f64) -> f64 {
        App.compute(PhantomData::<()>, (low, high))
    }

    #[test]
    fn the_provider_and_the_function_agree() {
        assert_eq!(daily_mean(4.0, 11.0), 7.5);
        assert_eq!(mean(4.0, 11.0), 7.5);
    }
}

/// ## Forms: names, inputs, and generic parameters.
pub mod forms {
    use core::str::FromStr;

    use cgp::extra::handler::Computer;
    use cgp::prelude::*;

    pub struct Circle(pub f64);

    #[cgp_computer(MakeCircle)]
    pub fn circle(radius: f64) -> Circle {
        Circle(radius)
    }

    #[cgp_computer]
    pub fn one() -> u8 {
        1
    }

    #[cgp_computer]
    pub fn sum((a, b): (u8, u8)) -> u8 {
        a + b
    }

    #[cgp_computer]
    pub fn parse<T: FromStr>(text: String, _target: PhantomData<T>) -> Option<T> {
        text.parse().ok()
    }

    #[test]
    fn each_form_computes() {
        assert_eq!(MakeCircle::compute(&(), PhantomData::<()>, 1.0).0, 1.0);
        assert_eq!(One::compute(&(), PhantomData::<()>, ()), 1);
        assert_eq!(Sum::compute(&(), PhantomData::<()>, (1, 2)), 3);
        assert_eq!(
            Parse::compute(&(), PhantomData::<()>, ("7".to_owned(), PhantomData::<u8>)),
            Some(7)
        );
    }
}

/// ### Fallible functions, and an error that counts as a success.
pub mod fallible_functions {
    use cgp::extra::handler::{CanCompute, CanTryCompute, ComputerComponent, TryComputerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_computer]
    pub fn checked_mean(low: f64, high: f64) -> Result<f64, anyhow::Error> {
        anyhow::ensure!(low <= high, "{low} is above {high}");

        Ok((low + high) / 2.0)
    }

    #[cgp_computer]
    pub fn parse(text: String) -> anyhow::Result<f64> {
        Ok(text.trim().parse()?)
    }

    pub struct Checked;
    pub struct Hidden;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: CheckedMean,
            @cgp.extra.handler.TryComputerComponent.Checked: CheckedMean,
            @cgp.extra.handler.TryComputerComponent.Hidden: Parse,
        }
    }

    #[test]
    fn one_error_is_a_failure() {
        let error = App
            .try_compute(PhantomData::<Checked>, (2.0, 1.0))
            .unwrap_err();

        assert_eq!(error.to_string(), "2 is above 1");
        assert!(App.compute(PhantomData::<()>, (2.0, 1.0)).is_err());
        assert!(
            App.try_compute(PhantomData::<Hidden>, "warm".to_owned())
                .unwrap()
                .is_err()
        );
    }
}

/// ### The components that it serves.
pub mod the_components_that_it_serves {
    use core::fmt::Display;

    use cgp::extra::handler::{
        AsyncComputerComponent, AsyncComputerRefComponent, ComputerComponent, ComputerRefComponent,
        HandlerComponent, HandlerRefComponent, TryComputerComponent, TryComputerRefComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_computer]
    pub fn show<T: Display>(value: T) -> String {
        value.to_string()
    }

    #[cgp_computer]
    pub async fn size(text: &str) -> usize {
        text.len()
    }

    #[cgp_computer]
    pub fn widen<T: Into<u64> + Copy>(value: &T) -> u64 {
        (*value).into()
    }

    pub struct Sync;

    delegate_components! {
        Sync {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler: Show,
        }
    }

    check_components! {
        Sync {
            [
                ComputerComponent,
                ComputerRefComponent,
                TryComputerComponent,
                TryComputerRefComponent,
                AsyncComputerComponent,
                AsyncComputerRefComponent,
                HandlerComponent,
                HandlerRefComponent,
            ]: ((), u64),
        }
    }

    pub struct Async;

    delegate_components! {
        Async {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler: Size,
        }
    }

    check_components! {
        Async {
            [AsyncComputerComponent, HandlerComponent]: <'a> ((), &'a str),
            [AsyncComputerRefComponent, HandlerRefComponent]: ((), str),
        }
    }

    pub struct Wide;

    delegate_components! {
        Wide {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerRefComponent: Widen,
        }
    }

    check_components! {
        Wide {
            ComputerRefComponent: ((), u8),
        }
    }
}

/// ## Errors: the lifetime written out.
pub mod errors {
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn first<'a>(text: &'a str) -> &'a str {
        text
    }
}
