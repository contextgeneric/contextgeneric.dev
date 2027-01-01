//! Code from `docs/reference/handlers/monads/or_else.md` — *`OrElse`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
    use cgp::extra::monad::monadic::ident::IdentMonadic;
    use cgp::extra::monad::monadic::or_else::OrElse;
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, String> {
        text.parse().map_err(|_| text)
    }

    #[cgp_computer]
    pub fn read_word(text: String) -> Result<f64, String> {
        match text.as_str() {
            "freezing" => Ok(0.0),
            "boiling" => Ok(100.0),
            _ => Err(text),
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeHandlers<Product![ParseCelsius, OrElse<IdentMonadic, ReadWord>]>,
        }
    }

    pub fn parse(text: &str) -> Result<f64, String> {
        App.compute(PhantomData::<()>, text.to_owned())
    }

    #[test]
    fn the_word_is_the_fallback() {
        assert_eq!(parse("21.5"), Ok(21.5));
        assert_eq!(parse("boiling"), Ok(100.0));
        assert_eq!(parse("warm"), Err("warm".to_owned()));
    }
}

/// ## Forms: another error type after the step.
pub mod forms {
    use cgp::extra::handler::{CanCompute, ComputerComponent, PipeHandlers};
    use cgp::extra::monad::monadic::ident::IdentMonadic;
    use cgp::extra::monad::monadic::or_else::OrElse;
    use cgp::prelude::*;

    use super::example::ParseCelsius;

    #[cgp_computer]
    pub fn count(text: String) -> Result<f64, usize> {
        Err(text.len())
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: PipeHandlers<Product![ParseCelsius, OrElse<IdentMonadic, Count>]>,
        }
    }

    #[test]
    fn the_error_has_the_type_of_the_step() {
        assert_eq!(App.compute(PhantomData::<()>, "warm".to_owned()), Err(4));
    }
}
