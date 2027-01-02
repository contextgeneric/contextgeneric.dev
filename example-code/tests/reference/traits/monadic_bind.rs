//! Code from `docs/reference/handlers/monads/monadic_bind.md` — *`MonadicBind`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, Computer, ComputerComponent};
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::extra::monad::traits::MonadicBind;
    use cgp::prelude::*;

    pub struct OptionMonadic;

    pub struct OnSome<Cont>(pub PhantomData<Cont>);

    impl<Cont> MonadicBind<Cont> for OptionMonadic {
        type Bound = OnSome<Cont>;
    }

    #[cgp_provider]
    impl<Context, Code, T, U, Cont> Computer<Context, Code, Option<T>> for OnSome<Cont>
    where
        Cont: Computer<Context, Code, T, Output = Option<U>>,
    {
        type Output = Option<U>;

        fn compute(context: &Context, code: PhantomData<Code>, input: Option<T>) -> Option<U> {
            Cont::compute(context, code, input?)
        }
    }

    #[cgp_computer]
    pub fn first_word(text: String) -> Option<String> {
        text.split_whitespace().next().map(str::to_owned)
    }

    #[cgp_computer]
    pub fn parse_number(word: String) -> Option<f64> {
        word.parse().ok()
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeMonadic<OptionMonadic, Product![FirstWord, ParseNumber]>,
        }
    }

    pub fn leading_number(text: &str) -> Option<f64> {
        App.compute(PhantomData::<()>, text.to_owned())
    }

    #[test]
    fn the_chain_stops_at_none() {
        assert_eq!(leading_number("21.5 degrees"), Some(21.5));
        assert_eq!(leading_number("warm"), None);
        assert_eq!(leading_number(" "), None);
    }
}
