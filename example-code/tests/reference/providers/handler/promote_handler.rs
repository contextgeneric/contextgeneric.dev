//! Code from `docs/reference/handlers/combinators/promote_handler.md` — *`PromoteHandler`*.

/// The example at the top of the page.
pub mod example {
    use core::time::Duration;

    use cgp::extra::handler::{
        AsyncComputer, AsyncComputerComponent, CanHandle, HandlerComponent, PromoteHandler,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new ReadInTime)]
    #[handle_error]
    impl<Code> AsyncComputer<Code, String> {
        type Output = Result<String, Error>;

        async fn compute_async(
            &self,
            _code: PhantomData<Code>,
            path: String,
            #[implicit] limit: Duration,
        ) -> Result<String, Error> {
            match tokio::time::timeout(limit, tokio::fs::read_to_string(&path)).await {
                Ok(Ok(text)) => Ok(text),
                _ => Err(raise_error!("no reading from {path}")),
            }
        }
    }

    #[derive(HasField)]
    pub struct Station {
        pub limit: Duration,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.AsyncComputerComponent: ReadInTime,
            @cgp.extra.handler.HandlerComponent: PromoteHandler<ReadInTime>,
        }
    }

    pub async fn read(station: &Station, path: String) -> Result<String, anyhow::Error> {
        station.handle(PhantomData::<()>, path).await
    }

    #[tokio::test]
    async fn an_err_is_the_failure() {
        use cgp::extra::handler::CanComputeAsync;

        let station = Station {
            limit: Duration::from_secs(5),
        };
        let path = std::env::temp_dir().join("cgp-website-combinators-handler");
        std::fs::write(&path, "21.5").unwrap();
        let path = path.to_str().unwrap().to_owned();

        assert_eq!(read(&station, path).await.unwrap(), "21.5");

        let missing = "/no/such/file".to_owned();

        assert_eq!(
            read(&station, missing.clone())
                .await
                .unwrap_err()
                .to_string(),
            "no reading from /no/such/file"
        );
        assert!(
            station
                .compute_async(PhantomData::<()>, missing)
                .await
                .is_err()
        );
    }
}

/// ## Forms: the entries for a borrowed input, and `PromoteAsyncComputer` in its place.
pub mod forms {
    use cgp::extra::handler::{
        AsyncComputer, AsyncComputerComponent, AsyncComputerRefComponent, CanHandle,
        HandlerComponent, HandlerRefComponent, PromoteAsyncComputer, PromoteHandler,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new Refuse)]
    #[handle_error]
    impl<'a, Code> AsyncComputer<Code, &'a str> {
        type Output = Result<usize, Error>;

        async fn compute_async(
            &self,
            _code: PhantomData<Code>,
            _text: &'a str,
        ) -> Result<usize, Error> {
            Err(raise_error!("refused"))
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.AsyncComputerRefComponent: PromoteHandler<Refuse>,
            @cgp.extra.handler.HandlerRefComponent: PromoteHandler<Refuse>,
            @cgp.extra.handler.HandlerComponent: PromoteAsyncComputer<Refuse>,
        }
    }

    check_components! {
        App {
            [AsyncComputerRefComponent, HandlerRefComponent]: ((), str),
        }
    }

    #[tokio::test]
    async fn the_err_is_a_success() {
        assert!(App.handle(PhantomData::<()>, "any").await.unwrap().is_err());
    }
}
