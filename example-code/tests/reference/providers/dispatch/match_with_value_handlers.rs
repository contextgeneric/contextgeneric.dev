//! Code from `docs/reference/handlers/dispatch/match_with_value_handlers.md` — *`MatchWithValueHandlers`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use core::fmt::Display;

    use cgp::extra::dispatch::MatchWithValueHandlers;
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Reading {
        Temperature(f64),
        DewPoint(f64),
        Humidity(u8),
    }

    #[cgp_computer]
    pub fn show<Value: Display>(value: Value) -> String {
        value.to_string()
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithValueHandlers<Show>,
        }
    }

    #[test]
    fn the_payload_is_shown() {
        assert_eq!(App.compute(PhantomData::<()>, Reading::Humidity(40)), "40");
    }
}

/// ## Forms: without a provider, the payload goes back to the context.
pub mod forms {
    use cgp::extra::dispatch::MatchWithValueHandlers;
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    use super::super::match_with_handlers::example::{Reading, ShowHumidity, ShowTemperature};

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.<Code> Code.f64: ShowTemperature,
            @cgp.extra.handler.ComputerComponent.<Code> Code.u8: ShowHumidity,
            @cgp.extra.handler.ComputerComponent.<Code> Code.Reading: MatchWithValueHandlers,
        }
    }

    #[test]
    fn the_table_chooses() {
        assert_eq!(
            App.compute(PhantomData::<()>, Reading::DewPoint(11.5)),
            "11.5°"
        );
    }
}

/// ### A reference as the input.
pub mod a_reference_as_the_input {
    use cgp::prelude::*;

    use super::example::Reading;

    use core::ops::AddAssign;

    use cgp::extra::dispatch::MatchWithValueHandlersMut;
    use cgp::extra::handler::{CanCompute, ComputerComponent};

    #[cgp_computer]
    pub fn double<Value: AddAssign + Copy>(value: &mut Value) {
        let copy = *value;
        *value += copy;
    }

    pub struct Doubler;

    delegate_components! {
        Doubler {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithValueHandlersMut<Double>,
        }
    }

    pub fn double_reading(reading: &mut Reading) {
        Doubler.compute(PhantomData::<()>, reading)
    }

    #[test]
    fn the_payload_changes_in_its_place() {
        let mut reading = Reading::Humidity(20);

        double_reading(&mut reading);

        assert!(matches!(reading, Reading::Humidity(40)));
    }
}

/// ### A reference as the input: the shared one, and an enum that borrows.
pub mod a_shared_reference {
    use cgp::extra::dispatch::MatchWithValueHandlersRef;
    use cgp::extra::handler::{
        AsyncComputerComponent, AsyncComputerRefComponent, CanCompute, ComputerComponent,
        ComputerRefComponent,
    };
    use cgp::prelude::*;

    use super::example::{Reading, Show};

    #[derive(CgpData)]
    pub enum Token<'a> {
        Word(&'a str),
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithValueHandlersRef<Show>,
            @cgp.extra.handler.AsyncComputerComponent: MatchWithValueHandlersRef<Show>,
            @cgp.extra.handler.ComputerRefComponent: MatchWithValueHandlersRef<Show>,
            @cgp.extra.handler.AsyncComputerRefComponent: MatchWithValueHandlersRef<Show>,
        }
    }

    check_components! {
        App {
            [ComputerComponent, AsyncComputerComponent]: <'a> ((), &'a Reading),
            [ComputerRefComponent, AsyncComputerRefComponent]: ((), Reading),
        }
    }

    pub fn show_word(text: &str) -> String {
        App.compute(PhantomData::<()>, &Token::Word(text))
    }

    #[test]
    fn the_word_can_be_short_lived() {
        assert_eq!(show_word(&"roof".to_owned()), "roof");
    }
}
