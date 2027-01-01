//! Code from `docs/reference/handlers/monads/index.md`, the page of the group.

/// ## Example.
pub mod example {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::extra::monad::monadic::or_else::OrElseMonadic;
    use cgp::extra::monad::providers::PipeMonadic;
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

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeMonadic<OrElseMonadic, Product![ParseCelsius, ParseFahrenheit]>,
        }
    }

    pub fn parse(text: &str) -> Result<f64, String> {
        App.compute(PhantomData::<()>, text.to_owned())
    }

    fn near(left: Result<f64, String>, right: f64) -> bool {
        left.is_ok_and(|value| (value - right).abs() < 1e-9)
    }

    #[test]
    fn the_first_success_ends_the_chain() {
        assert!(near(parse("21.5"), 21.5));
        assert!(near(parse("70.7F"), 21.5));
        assert_eq!(parse("warm"), Err("warm".to_owned()));
    }
}

/// ## The monad markers: the two chains in plain Rust.
pub mod in_plain_rust {
    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::extra::monad::monadic::and_then::AndThenMonadic;
    use cgp::extra::monad::monadic::ident::IdentMonadic;
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::prelude::*;

    #[cgp_computer]
    pub fn up(value: u8) -> Result<u8, &'static str> {
        value.checked_add(1).ok_or("overflow")
    }

    #[cgp_computer]
    pub fn down(value: u8) -> u8 {
        value - 1
    }

    pub struct Checked;
    pub struct Plain;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent.Checked: PipeMonadic<AndThenMonadic, Product![Up, Up, Up]>,
            @cgp.extra.handler.ComputerComponent.Plain: PipeMonadic<IdentMonadic, Product![Down, Down, Down]>,
        }
    }

    #[test]
    fn the_results_agree() {
        for value in [1, 253] {
            assert_eq!(
                App.compute(PhantomData::<Checked>, value),
                up(value).and_then(up).and_then(up)
            );
        }

        assert_eq!(App.compute(PhantomData::<Plain>, 9), down(down(down(9))));
    }
}
