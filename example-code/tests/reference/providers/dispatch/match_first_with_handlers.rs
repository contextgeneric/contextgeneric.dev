//! Code from `docs/reference/handlers/dispatch/match_first_with_handlers.md` — *`MatchFirstWithHandlers`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::dispatch::{
        ExtractFirstFieldAndHandle, HandleFirstFieldValue, MatchFirstWithHandlers,
    };
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Reading {
        Temperature(f64),
        Humidity(u8),
    }

    #[cgp_computer]
    pub fn show_temperature(celsius: f64, digits: usize) -> String {
        format!("{celsius:.digits$}°")
    }

    #[cgp_computer]
    pub fn show_humidity(percent: u8, _digits: usize) -> String {
        format!("{percent} %")
    }

    pub type On<Name, Handler> = ExtractFirstFieldAndHandle<Name, HandleFirstFieldValue<Handler>>;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchFirstWithHandlers<Product![
                On<Symbol!("Temperature"), ShowTemperature>,
                On<Symbol!("Humidity"), ShowHumidity>,
            ]>,
        }
    }

    pub fn show(reading: Reading, digits: usize) -> String {
        App.compute(PhantomData::<()>, (reading, digits))
    }

    #[test]
    fn each_handler_gets_the_digits() {
        assert_eq!(show(Reading::Temperature(21.25), 2), "21.25°");
        assert_eq!(show(Reading::Humidity(40), 2), "40 %");
    }
}

/// ### One handler for every variant: the pair goes back to the context.
pub mod one_handler_for_every_variant {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    use super::example::{Reading, ShowHumidity, ShowTemperature};

    use cgp::extra::dispatch::MatchFirstWithValueHandlers;

    pub struct ByInput;

    delegate_components! {
        ByInput {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.<Code> Code.(f64, usize): ShowTemperature,
            @cgp.extra.handler.ComputerComponent.<Code> Code.(u8, usize): ShowHumidity,
            @cgp.extra.handler.ComputerComponent.<Code> Code.(Reading, usize):
                MatchFirstWithValueHandlers,
        }
    }

    #[test]
    fn the_table_chooses() {
        assert_eq!(
            ByInput.compute(PhantomData::<()>, (Reading::Temperature(21.25), 1)),
            "21.2°"
        );
    }
}

/// ### One handler for every variant: each form of the table.
pub mod each_form {
    use core::fmt::Display;

    use cgp::core::field::traits::StaticString;
    use cgp::core::field::types::Field;
    use cgp::extra::dispatch::{
        MatchFirstWithFieldHandlers, MatchFirstWithFieldHandlersMut,
        MatchFirstWithFieldHandlersRef, MatchFirstWithHandlersMut, MatchFirstWithHandlersRef,
        MatchFirstWithValueHandlers, MatchFirstWithValueHandlersMut,
        MatchFirstWithValueHandlersRef,
    };
    use cgp::extra::handler::ComputerComponent;
    use cgp::prelude::*;

    use super::example::{On, Reading};

    #[cgp_computer]
    pub fn pad<Value: Display>(value: Value, width: usize) -> String {
        format!("{value:>width$}")
    }

    #[cgp_computer]
    pub fn name<Tag: StaticString, Value>(
        _field: Field<Tag, Value>,
        _width: usize,
    ) -> &'static str {
        Tag::VALUE
    }

    pub type Pads = Product![On<Symbol!("Temperature"), Pad>, On<Symbol!("Humidity"), Pad>];

    pub struct ByValue;
    pub struct ByName;
    pub struct ByHand;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.ByValue.(Reading, usize): MatchFirstWithValueHandlers<Pad>,
            @cgp.extra.handler.ComputerComponent.ByName.(Reading, usize): MatchFirstWithFieldHandlers<Name>,
            @cgp.extra.handler.ComputerComponent.ByValue.<'a> (&'a Reading, usize): MatchFirstWithValueHandlersRef<Pad>,
            @cgp.extra.handler.ComputerComponent.ByName.<'a> (&'a Reading, usize): MatchFirstWithFieldHandlersRef<Name>,
            @cgp.extra.handler.ComputerComponent.ByHand.<'a> (&'a Reading, usize): MatchFirstWithHandlersRef<Pads>,
            @cgp.extra.handler.ComputerComponent.ByValue.<'a> (&'a mut Reading, usize): MatchFirstWithValueHandlersMut<Pad>,
            @cgp.extra.handler.ComputerComponent.ByName.<'a> (&'a mut Reading, usize): MatchFirstWithFieldHandlersMut<Name>,
            @cgp.extra.handler.ComputerComponent.ByHand.<'a> (&'a mut Reading, usize): MatchFirstWithHandlersMut<Pads>,
        }
    }

    check_components! {
        App {
            ComputerComponent: [(ByValue, (Reading, usize)), (ByName, (Reading, usize))],
            ComputerComponent: [
                <'a> (ByValue, (&'a Reading, usize)),
                <'a> (ByName, (&'a Reading, usize)),
                <'a> (ByHand, (&'a Reading, usize)),
                <'a> (ByValue, (&'a mut Reading, usize)),
                <'a> (ByName, (&'a mut Reading, usize)),
                <'a> (ByHand, (&'a mut Reading, usize)),
            ],
        }
    }
}
