//! Code from `docs/concepts/monadic-handlers.md` — *Monadic handlers*.

/// The functions at the top of the page.
pub mod with_functions {
    pub fn parse_celsius(text: String) -> Result<f64, String> {
        text.parse().map_err(|_| text)
    }

    pub fn parse_fahrenheit(text: String) -> Result<f64, String> {
        let degrees = text
            .strip_suffix('F')
            .and_then(|number| number.parse::<f64>().ok());

        match degrees {
            Some(degrees) => Ok((degrees - 32.0) / 1.8),
            None => Err(text),
        }
    }

    pub fn parse(text: String) -> Result<f64, String> {
        parse_celsius(text).or_else(parse_fahrenheit)
    }

    #[test]
    fn the_second_function_tries_after_the_first() {
        assert_eq!(parse("21.5".to_owned()), Ok(21.5));
        assert_eq!(parse("32F".to_owned()), Ok(0.0));
        assert_eq!(parse("warm".to_owned()), Err("warm".to_owned()));
    }
}

/// ## A list of attempts, and ## The rule between two steps
pub mod chains {
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, String> {
        text.parse().map_err(|_| text)
    }

    #[cgp_computer]
    pub fn parse_fahrenheit(text: String) -> Result<f64, String> {
        let degrees = text
            .strip_suffix('F')
            .and_then(|number| number.parse::<f64>().ok());

        match degrees {
            Some(degrees) => Ok((degrees - 32.0) / 1.8),
            None => Err(text),
        }
    }

    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::extra::monad::monadic::or_else::OrElseMonadic;
    use cgp::extra::monad::providers::PipeMonadic;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeMonadic<OrElseMonadic, Product![ParseCelsius, ParseFahrenheit]>,
        }
    }

    pub fn parse_reading(text: &str) -> Result<f64, String> {
        App.compute(PhantomData::<()>, text.to_owned())
    }

    use cgp::extra::monad::monadic::and_then::AndThenMonadic;

    #[cgp_computer]
    pub fn increment(value: u8) -> Result<u8, &'static str> {
        value.checked_add(1).ok_or("overflow")
    }

    pub struct Counter;

    delegate_components! {
        Counter {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeMonadic<AndThenMonadic, Product![Increment, Increment, Increment]>,
        }
    }

    #[test]
    fn the_first_success_ends_the_attempts() {
        assert_eq!(parse_reading("21.5"), Ok(21.5));
        assert!((parse_reading("70.7F").unwrap() - 21.5).abs() < 1e-9);
        assert_eq!(parse_reading("warm"), Err("warm".to_owned()));
    }

    #[test]
    fn the_first_error_ends_the_chain() {
        assert_eq!(Counter.compute(PhantomData::<()>, 1_u8), Ok(4));
        assert_eq!(Counter.compute(PhantomData::<()>, 254_u8), Err("overflow"));
    }
}
