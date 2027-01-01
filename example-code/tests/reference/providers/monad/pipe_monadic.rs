//! Code from `docs/reference/handlers/monads/pipe_monadic.md` — *`PipeMonadic`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::extra::monad::monadic::and_then::AndThenMonadic;
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::prelude::*;

    #[derive(Debug, PartialEq)]
    pub enum Fault {
        TooHot,
        TooDry,
    }

    #[cgp_computer]
    pub fn check_heat((celsius, percent): (f64, u8)) -> Result<(f64, u8), Fault> {
        if celsius > 60.0 {
            Err(Fault::TooHot)
        } else {
            Ok((celsius, percent))
        }
    }

    #[cgp_computer]
    pub fn check_air((celsius, percent): (f64, u8)) -> Result<f64, Fault> {
        if percent < 5 {
            Err(Fault::TooDry)
        } else {
            Ok(celsius)
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeMonadic<AndThenMonadic, Product![CheckHeat, CheckAir]>,
        }
    }

    pub fn check(celsius: f64, percent: u8) -> Result<f64, Fault> {
        App.compute(PhantomData::<()>, (celsius, percent))
    }

    #[test]
    fn the_first_fault_ends_the_chain() {
        assert_eq!(check(21.5, 40), Ok(21.5));
        assert_eq!(check(70.0, 1), Err(Fault::TooHot));
        assert_eq!(check(21.5, 1), Err(Fault::TooDry));
    }
}

/// ### A `Result` inside a `Result`: each row of the table.
pub mod a_result_inside_a_result {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::extra::monad::monadic::and_then::{AndThenMonadic, AndThenMonadicTrans};
    use cgp::extra::monad::monadic::or_else::{OrElseMonadic, OrElseMonadicTrans};
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::prelude::*;

    type Left = Result<Result<u8, char>, bool>;
    type Right = Result<u8, Result<char, bool>>;

    /// Each step takes the value that goes on, and returns the output that the test chose.
    #[cgp_computer]
    pub fn start_left(start: Left) -> Left {
        start
    }

    #[cgp_computer]
    pub fn start_right(start: Right) -> Right {
        start
    }

    #[cgp_computer]
    pub fn from_ok_ok(value: u8) -> Left {
        Ok(Ok(value + 1))
    }

    #[cgp_computer]
    pub fn from_ok_err(_value: char) -> Left {
        Ok(Err('z'))
    }

    #[cgp_computer]
    pub fn from_err_ok(_value: char) -> Right {
        Err(Ok('z'))
    }

    #[cgp_computer]
    pub fn from_err_err(value: bool) -> Right {
        Err(Err(!value))
    }

    pub struct OkOk;
    pub struct OkErr;
    pub struct ErrOk;
    pub struct ErrErr;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.OkOk:
                PipeMonadic<AndThenMonadicTrans<AndThenMonadic>, Product![StartLeft, FromOkOk]>,
            @cgp.extra.handler.ComputerComponent.OkErr:
                PipeMonadic<OrElseMonadicTrans<AndThenMonadic>, Product![StartLeft, FromOkErr]>,
            @cgp.extra.handler.ComputerComponent.ErrOk:
                PipeMonadic<AndThenMonadicTrans<OrElseMonadic>, Product![StartRight, FromErrOk]>,
            @cgp.extra.handler.ComputerComponent.ErrErr:
                PipeMonadic<OrElseMonadicTrans<OrElseMonadic>, Product![StartRight, FromErrErr]>,
        }
    }

    #[test]
    fn one_place_goes_on() {
        let left = |start: Left| {
            (
                App.compute(PhantomData::<OkOk>, start),
                App.compute(PhantomData::<OkErr>, start),
            )
        };

        assert_eq!(left(Ok(Ok(1))), (Ok(Ok(2)), Ok(Ok(1))));
        assert_eq!(left(Ok(Err('a'))), (Ok(Err('a')), Ok(Err('z'))));
        assert_eq!(left(Err(true)), (Err(true), Err(true)));

        let right = |start: Right| {
            (
                App.compute(PhantomData::<ErrOk>, start),
                App.compute(PhantomData::<ErrErr>, start),
            )
        };

        assert_eq!(right(Ok(1)), (Ok(1), Ok(1)));
        assert_eq!(right(Err(Ok('a'))), (Err(Ok('z')), Err(Ok('a'))));
        assert_eq!(right(Err(Err(true))), (Err(Err(true)), Err(Err(false))));
    }
}

/// ### For a component that can fail.
pub mod for_a_component_that_can_fail {
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::prelude::*;

    use cgp::extra::handler::{CanTryCompute, TryComputerComponent};
    use cgp::extra::monad::monadic::or_else::OrElseMonadic;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_computer]
    pub fn read_cache(name: String) -> Result<Result<f64, String>, anyhow::Error> {
        anyhow::ensure!(!name.is_empty(), "the sensor has no name");

        Ok(if name == "roof" { Ok(21.5) } else { Err(name) })
    }

    #[cgp_computer]
    pub fn read_default(name: String) -> Result<Result<f64, String>, anyhow::Error> {
        Ok(if name == "cellar" {
            Ok(12.0)
        } else {
            Err(name)
        })
    }

    pub struct Station;

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                PipeMonadic<OrElseMonadic, Product![ReadCache, ReadDefault]>,
        }
    }

    #[test]
    fn the_error_of_the_context_ends_the_chain() {
        assert_eq!(
            Station
                .try_compute(PhantomData::<()>, "cellar".to_owned())
                .unwrap(),
            Ok(12.0)
        );
        assert_eq!(
            Station
                .try_compute(PhantomData::<()>, "attic".to_owned())
                .unwrap(),
            Err("attic".to_owned())
        );
        assert!(
            Station
                .try_compute(PhantomData::<()>, String::new())
                .is_err()
        );
    }
}

/// ### Attempts with the error of the context.
pub mod attempts_with_the_error_of_the_context {
    use cgp::extra::handler::{CanTryCompute, TryComputerComponent};
    use cgp::extra::monad::monadic::or_else::OrElseMonadic;
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use cgp::extra::handler::PromoteTryComputer;

    #[cgp_computer]
    pub fn read_sensor(path: String) -> Result<f64, anyhow::Error> {
        Ok(std::fs::read_to_string(path)?.trim().parse()?)
    }

    #[cgp_computer]
    pub fn last_known(error: anyhow::Error) -> Result<f64, anyhow::Error> {
        eprintln!("the last known value is used: {error}");

        Ok(20.0)
    }

    pub struct Robust;

    delegate_components! {
        Robust {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                PromoteTryComputer<PipeMonadic<OrElseMonadic, Product![ReadSensor, LastKnown]>>,
        }
    }

    #[test]
    fn the_second_step_gets_the_error() {
        assert_eq!(
            Robust
                .try_compute(PhantomData::<()>, "/no/such/file".to_owned())
                .unwrap(),
            20.0
        );
    }
}

/// ## Expansion: the nest for a list of three.
pub mod expansion {
    use cgp::core::component::DelegateComponent;
    use cgp::extra::handler::{ComposeHandlers, ComputerComponent};
    use cgp::extra::monad::monadic::and_then::{AndThen, AndThenMonadic};
    use cgp::extra::monad::monadic::ident::IdentMonadic;
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::prelude::*;

    pub struct A;
    pub struct B;
    pub struct C;

    pub type Nest =
        ComposeHandlers<A, AndThen<IdentMonadic, ComposeHandlers<B, AndThen<IdentMonadic, C>>>>;

    pub trait Same<T> {}

    impl<T> Same<T> for T {}

    pub const fn same<Left: Same<Right>, Right>() {}

    const _: () =
        same::<
            <PipeMonadic<AndThenMonadic, Product![A, B, C]> as DelegateComponent<
                ComputerComponent,
            >>::Delegate,
            Nest,
        >();
}
