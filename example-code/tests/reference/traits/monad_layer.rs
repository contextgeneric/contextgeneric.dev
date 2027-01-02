//! Code from `docs/reference/handlers/monads/monad_layer.md` — *`MonadLayer`*.

/// The example at the top of the page. The marker and its step are those of the page on
/// `MonadicBind`, which stand beside the impl.
pub mod example {
    use cgp::extra::handler::Computer;
    use cgp::extra::monad::traits::MonadicBind;

    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::extra::monad::monadic::and_then::AndThenMonadicTrans;
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::extra::monad::traits::MonadLayer;
    use cgp::prelude::*;

    impl<T> MonadLayer<Option<T>> for OptionMonadic {
        type Value = T;

        fn lift(value: T) -> Option<T> {
            Some(value)
        }
    }

    #[cgp_computer]
    pub fn first_word(text: String) -> Option<Result<String, String>> {
        text.split_whitespace()
            .next()
            .map(|word| Ok(word.to_owned()))
    }

    #[cgp_computer]
    pub fn parse_number(word: String) -> Option<Result<f64, String>> {
        Some(word.parse().map_err(|_| word))
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent:
                PipeMonadic<AndThenMonadicTrans<OptionMonadic>, Product![FirstWord, ParseNumber]>,
        }
    }

    pub fn leading_number(text: &str) -> Option<Result<f64, String>> {
        App.compute(PhantomData::<()>, text.to_owned())
    }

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

    #[test]
    fn each_layer_can_end_the_chain() {
        assert_eq!(leading_number("21.5 degrees"), Some(Ok(21.5)));
        assert_eq!(leading_number("warm"), Some(Err("warm".to_owned())));
        assert_eq!(leading_number(" "), None);
    }
}

/// ## Forms: each row of the table.
pub mod forms {
    use cgp::extra::monad::monadic::and_then::AndThenMonadic;
    use cgp::extra::monad::monadic::ident::IdentMonadic;
    use cgp::extra::monad::monadic::or_else::OrElseMonadic;
    use cgp::extra::monad::traits::MonadLayer;

    #[test]
    fn each_marker_lifts_its_value() {
        assert_eq!(<IdentMonadic as MonadLayer<u8>>::lift(1), 1);
        assert_eq!(
            <AndThenMonadic as MonadLayer<Result<u8, char>>>::lift(1),
            Ok(1)
        );
        assert_eq!(
            <OrElseMonadic as MonadLayer<Result<u8, char>>>::lift('a'),
            Err('a')
        );
    }
}
