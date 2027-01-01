//! Code from `docs/reference/handlers/combinators/use_input_delegate.md` — *`UseInputDelegate`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent, UseInputDelegate};
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn show_degrees(degrees: f64) -> String {
        format!("{degrees:.1}°")
    }

    #[cgp_computer]
    pub fn show_rain(rain: bool) -> String {
        if rain { "rain" } else { "dry" }.to_owned()
    }

    pub struct App;

    delegate_components! {
        App {
            ComputerComponent: UseInputDelegate<new DisplayTable {
                f64: ShowDegrees,
                bool: ShowRain,
            }>,
        }
    }

    #[test]
    fn the_input_chooses() {
        assert_eq!(App.compute(PhantomData::<()>, 21.5), "21.5°");
        assert_eq!(App.compute(PhantomData::<()>, true), "rain");
    }
}

/// ## Forms: nested with `UseDelegate`, and every component.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputerComponent, AsyncComputerRefComponent, CanCompute, ComputerComponent,
        ComputerRefComponent, HandlerComponent, HandlerRefComponent, TryComputerComponent,
        TryComputerRefComponent, UseInputDelegate,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::ShowDegrees;

    #[cgp_computer]
    pub fn length(text: &str) -> usize {
        text.len()
    }

    pub struct Show;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.ComputerComponent: UseInputDelegate<new ComputerTable { f64: ShowDegrees }>,
            @cgp.extra.handler.TryComputerComponent: UseInputDelegate<new TryComputerTable { f64: ShowDegrees }>,
            @cgp.extra.handler.AsyncComputerComponent: UseInputDelegate<new AsyncComputerTable { f64: ShowDegrees }>,
            @cgp.extra.handler.HandlerComponent: UseInputDelegate<new HandlerTable { f64: ShowDegrees }>,
            @cgp.extra.handler.ComputerRefComponent: UseInputDelegate<new ComputerRefTable { str: Length }>,
            @cgp.extra.handler.TryComputerRefComponent: UseInputDelegate<new TryComputerRefTable { str: Length }>,
            @cgp.extra.handler.AsyncComputerRefComponent: UseInputDelegate<new AsyncComputerRefTable { str: Length }>,
            @cgp.extra.handler.HandlerRefComponent: UseInputDelegate<new HandlerRefTable { str: Length }>,
        }
    }

    check_components! {
        App {
            [ComputerComponent, TryComputerComponent, AsyncComputerComponent, HandlerComponent]: ((), f64),
            [ComputerRefComponent, TryComputerRefComponent, AsyncComputerRefComponent, HandlerRefComponent]: ((), str),
        }
    }

    pub struct Nested;

    delegate_components! {
        Nested {
            ComputerComponent: UseDelegate<new Codes {
                Show: UseInputDelegate<new ShowTable { f64: ShowDegrees }>,
            }>,
        }
    }

    #[test]
    fn the_code_and_then_the_input_choose() {
        assert_eq!(Nested.compute(PhantomData::<Show>, 21.5), "21.5°");
    }
}

/// ## Replacing it: with `open`, and in `DefaultNamespace`.
pub mod replacing_it {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    use super::example::{ShowDegrees, ShowRain};

    pub struct App;

    delegate_components! {
        App {
            open ComputerComponent;

            @ComputerComponent.<Code> Code.f64: ShowDegrees,
            @ComputerComponent.<Code> Code.bool: ShowRain,
        }
    }

    pub struct Joined;

    delegate_components! {
        Joined {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.<Code> Code.f64: ShowDegrees,
            @cgp.extra.handler.ComputerComponent.<Code> Code.bool: ShowRain,
        }
    }

    #[test]
    fn the_same_steps_answer() {
        assert_eq!(App.compute(PhantomData::<()>, 21.5), "21.5°");
        assert_eq!(App.compute(PhantomData::<()>, false), "dry");
        assert_eq!(Joined.compute(PhantomData::<()>, true), "rain");
    }
}
