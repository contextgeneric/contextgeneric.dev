//! Code from `docs/reference/handlers/dispatch/handle_field_value.md` — *`HandleFieldValue`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::StaticString;
    use cgp::core::field::types::Field;
    use cgp::extra::dispatch::{ExtractFieldAndHandle, HandleFieldValue, MatchWithHandlers};
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub enum Reading {
        Temperature(f64),
        Humidity(u8),
    }

    #[cgp_computer]
    pub fn show_temperature(celsius: f64) -> String {
        format!("{celsius:.1}°")
    }

    #[cgp_computer]
    pub fn show_with_name<Name: StaticString>(reading: Field<Name, u8>) -> String {
        format!("{} {} %", Name::VALUE, reading.value)
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: MatchWithHandlers<Product![
                ExtractFieldAndHandle<Symbol!("Temperature"), HandleFieldValue<ShowTemperature>>,
                ExtractFieldAndHandle<Symbol!("Humidity"), ShowWithName>,
            ]>,
        }
    }

    #[test]
    fn one_handler_gets_the_name() {
        assert_eq!(
            App.compute(PhantomData::<()>, Reading::Temperature(21.5)),
            "21.5°"
        );
        assert_eq!(
            App.compute(PhantomData::<()>, Reading::Humidity(40)),
            "Humidity 40 %"
        );
    }
}
