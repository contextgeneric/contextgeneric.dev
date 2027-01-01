//! Code from `docs/reference/handlers/monads/monadic_trans.md` — *`MonadicTrans`*.

/// The two examples at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanTryCompute, Computer, ComputerComponent, TryComputerComponent};
    use cgp::extra::monad::monadic::ident::IdentMonadic;
    use cgp::extra::monad::providers::PipeMonadic;
    use cgp::extra::monad::traits::{MonadLayer, MonadicBind, MonadicTrans};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    pub struct OptionMonadic;

    pub struct OptionMonadicTrans<M>(pub PhantomData<M>);

    pub struct OnSome<M, Cont>(pub PhantomData<(M, Cont)>);

    impl<Cont> MonadicBind<Cont> for OptionMonadic {
        type Bound = OnSome<IdentMonadic, Cont>;
    }

    impl<M> MonadicTrans<M> for OptionMonadic {
        type Stacked = OptionMonadicTrans<M>;
    }

    impl<M, Cont> MonadicBind<Cont> for OptionMonadicTrans<M>
    where
        M: MonadicBind<OnSome<M, Cont>>,
    {
        type Bound = M::Bound;
    }

    #[cgp_provider]
    impl<Context, Code, T, U, M, Cont> Computer<Context, Code, Option<T>> for OnSome<M, Cont>
    where
        Cont: Computer<Context, Code, T>,
        M: MonadLayer<Cont::Output, Value = Option<U>>,
    {
        type Output = Cont::Output;

        fn compute(context: &Context, code: PhantomData<Code>, input: Option<T>) -> Cont::Output {
            match input {
                Some(value) => Cont::compute(context, code, value),
                None => M::lift(None),
            }
        }
    }

    #[cgp_computer]
    pub fn read_line(path: String) -> Result<Option<String>, anyhow::Error> {
        Ok(std::fs::read_to_string(path)?
            .lines()
            .next()
            .map(str::to_owned))
    }

    #[cgp_computer]
    pub fn parse_number(line: String) -> Result<Option<f64>, anyhow::Error> {
        Ok(Some(line.parse()?))
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent:
                PipeMonadic<OptionMonadic, Product![ReadLine, ParseNumber]>,
        }
    }

    pub fn read_number(path: String) -> Result<Option<f64>, anyhow::Error> {
        App.try_compute(PhantomData::<()>, path)
    }

    #[test]
    fn the_error_and_none_both_end_the_chain() {
        let path = std::env::temp_dir().join("cgp-website-combinators-trans");
        std::fs::write(&path, "21.5\n").unwrap();
        let path = path.to_str().unwrap().to_owned();

        assert_eq!(read_number(path.clone()).unwrap(), Some(21.5));

        std::fs::write(&path, "").unwrap();

        assert_eq!(read_number(path).unwrap(), None);
        assert!(read_number("/no/such/file".to_owned()).is_err());
    }
}

/// ## Forms: the form of each marker of CGP.
pub mod forms {
    use cgp::extra::monad::monadic::and_then::{AndThenMonadic, AndThenMonadicTrans};
    use cgp::extra::monad::monadic::ident::IdentMonadic;
    use cgp::extra::monad::monadic::or_else::{OrElseMonadic, OrElseMonadicTrans};
    use cgp::extra::monad::traits::MonadicTrans;

    pub struct M;

    pub fn and_then(
        marker: <AndThenMonadic as MonadicTrans<M>>::Stacked,
    ) -> AndThenMonadicTrans<M> {
        marker
    }

    pub fn or_else(marker: <OrElseMonadic as MonadicTrans<M>>::Stacked) -> OrElseMonadicTrans<M> {
        marker
    }

    pub fn ident(marker: <IdentMonadic as MonadicTrans<M>>::Stacked) -> M {
        marker
    }
}
