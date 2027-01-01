//! Code from `docs/reference/handlers/combinators/promote_async.md` — *`PromoteAsync`*.

/// The example at the top of the page.
pub mod example {
    use core::num::ParseFloatError;

    use cgp::extra::handler::{
        CanHandle, HandlerComponent, PipeHandlers, PromoteAsync, TryComputer, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_computer]
    pub async fn read_sensor(path: String) -> Result<String, anyhow::Error> {
        Ok(tokio::fs::read_to_string(path).await?)
    }

    #[cgp_impl(new ParseCelsius)]
    #[handle_error]
    impl<Code> TryComputer<Code, String> {
        type Output = f64;

        fn try_compute(&self, _code: PhantomData<Code>, text: String) -> Result<f64, Error> {
            text.trim()
                .parse::<f64>()
                .raise_and_wrap_error::<ParseFloatError>("invalid reading {text:?}")
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerComponent:
                PipeHandlers<Product![ReadSensor, PromoteAsync<ParseCelsius>]>,
        }
    }

    pub async fn read(path: String) -> Result<f64, anyhow::Error> {
        App.handle(PhantomData::<()>, path).await
    }

    #[tokio::test]
    async fn the_reading_is_parsed() {
        let path = std::env::temp_dir().join("cgp-website-combinators-async");
        std::fs::write(&path, "21.5\n").unwrap();
        let path = path.to_str().unwrap().to_owned();

        assert_eq!(read(path.clone()).await.unwrap(), 21.5);

        std::fs::write(&path, "warm").unwrap();

        assert_eq!(
            read(path).await.unwrap_err().to_string(),
            "invalid reading \"warm\""
        );
    }
}

/// ## Forms: a `Computer`.
pub mod forms {
    use cgp::extra::handler::{AsyncComputerComponent, CanComputeAsync, PromoteAsync};
    use cgp::prelude::*;

    use crate::reference::components::handler::computer::example::ToFahrenheit;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.AsyncComputerComponent: PromoteAsync<ToFahrenheit>,
        }
    }

    #[tokio::test]
    async fn the_step_serves() {
        assert_eq!(App.compute_async(PhantomData::<()>, 0.0).await, 32.0);
    }
}
