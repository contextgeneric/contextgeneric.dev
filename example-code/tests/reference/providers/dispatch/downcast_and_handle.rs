//! Code from `docs/reference/handlers/dispatch/downcast_and_handle.md` — *`DowncastAndHandle`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::dispatch::{
        DowncastAndHandle, ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers,
    };
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Message {
        Temperature(f64),
        Storm(String),
        Frost,
    }

    #[derive(CgpData)]
    pub enum Alarm {
        Storm(String),
        Frost,
    }

    #[cgp_computer]
    pub fn show_temperature(celsius: f64) -> String {
        format!("{celsius:.1}°")
    }

    #[cgp_computer]
    pub fn show_alarm(alarm: Alarm) -> String {
        match alarm {
            Alarm::Storm(name) => format!("storm {name}"),
            Alarm::Frost => "frost".to_owned(),
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithHandlers<Product![
                ExtractFieldAndHandle<Symbol!("Temperature"), HandleFieldValue<ShowTemperature>>,
                DowncastAndHandle<Alarm, ShowAlarm>,
            ]>,
        }
    }

    #[test]
    fn the_arm_takes_both_alarms() {
        assert_eq!(App.compute(PhantomData::<()>, Message::Frost), "frost");
        assert_eq!(
            App.compute(PhantomData::<()>, Message::Storm("Ada".to_owned())),
            "storm Ada"
        );
        assert_eq!(
            App.compute(PhantomData::<()>, Message::Temperature(21.5)),
            "21.5°"
        );
    }
}

/// ## Forms: without a provider, the smaller enum goes back to the context.
pub mod forms {
    use cgp::extra::dispatch::{
        DowncastAndHandle, ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers,
    };
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    use super::example::{Alarm, Message, ShowAlarm, ShowTemperature};

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.<Code> Code.Alarm: ShowAlarm,
            @cgp.extra.handler.ComputerComponent.<Code> Code.Message: MatchWithHandlers<Product![
                DowncastAndHandle<Alarm>,
                ExtractFieldAndHandle<Symbol!("Temperature"), HandleFieldValue<ShowTemperature>>,
            ]>,
        }
    }

    #[test]
    fn the_table_chooses() {
        assert_eq!(App.compute(PhantomData::<()>, Message::Frost), "frost");
    }
}
