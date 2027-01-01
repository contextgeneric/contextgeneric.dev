//! Code from `docs/reference/handlers/combinators/promote_async_computer.md` — *`PromoteAsyncComputer`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use core::time::Duration;

    use cgp::extra::handler::{
        AsyncComputer, AsyncComputerComponent, CanHandle, HandlerComponent, PipeHandlers,
        PromoteAsyncComputer,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

    #[cgp_impl(new Throttle)]
    impl<Code, Input> AsyncComputer<Code, Input> {
        type Output = Input;

        async fn compute_async(
            &self,
            _code: PhantomData<Code>,
            input: Input,
            #[implicit] pause: Duration,
        ) -> Input {
            tokio::time::sleep(pause).await;
            input
        }
    }

    #[derive(HasField)]
    pub struct Station {
        pub pause: Duration,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerComponent:
                PipeHandlers<Product![ParseCelsius, PromoteAsyncComputer<Throttle>]>,
        }
    }

    pub async fn read(station: &Station, text: String) -> Result<f64, anyhow::Error> {
        station.handle(PhantomData::<()>, text).await
    }

    #[tokio::test]
    async fn the_chain_waits() {
        let station = Station {
            pause: Duration::from_millis(20),
        };
        let start = std::time::Instant::now();

        assert_eq!(read(&station, "21.5".to_owned()).await.unwrap(), 21.5);
        assert!(start.elapsed() >= Duration::from_millis(20));
        assert!(read(&station, "warm".to_owned()).await.is_err());
    }
}

/// ## Forms: the entries for a borrowed input.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputer, AsyncComputerComponent, AsyncComputerRefComponent, HandlerRefComponent,
        PromoteAsyncComputer,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new Length)]
    impl<'a, Code> AsyncComputer<Code, &'a str> {
        type Output = usize;

        async fn compute_async(&self, _code: PhantomData<Code>, text: &'a str) -> usize {
            text.len()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.AsyncComputerRefComponent: PromoteAsyncComputer<Length>,
            @cgp.extra.handler.HandlerRefComponent: PromoteAsyncComputer<Length>,
        }
    }

    check_components! {
        App {
            [AsyncComputerRefComponent, HandlerRefComponent]: ((), str),
        }
    }
}
