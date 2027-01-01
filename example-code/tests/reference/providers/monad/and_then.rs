//! Code from `docs/reference/handlers/monads/and_then.md` — *`AndThen`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
    use cgp::extra::monad::monadic::and_then::AndThen;
    use cgp::extra::monad::monadic::ident::IdentMonadic;
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, String> {
        text.parse().map_err(|_| text)
    }

    #[cgp_computer]
    pub fn check_range(celsius: f64) -> Result<f64, String> {
        if celsius > 60.0 {
            Err(format!("{celsius}"))
        } else {
            Ok(celsius)
        }
    }

    #[cgp_computer]
    pub fn show_result(result: Result<f64, String>) -> String {
        match result {
            Ok(celsius) => format!("{celsius:.1}°"),
            Err(text) => format!("not usable: {text}"),
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeHandlers<Product![ParseCelsius, AndThen<IdentMonadic, CheckRange>, ShowResult]>,
        }
    }

    pub fn display(text: &str) -> String {
        App.compute(PhantomData::<()>, text.to_owned())
    }

    #[test]
    fn the_check_runs_for_a_number() {
        assert_eq!(display("21.5"), "21.5°");
        assert_eq!(display("70"), "not usable: 70");
        assert_eq!(display("warm"), "not usable: warm");
    }
}
