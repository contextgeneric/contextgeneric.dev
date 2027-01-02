//! Code from `docs/reference/handlers/combinators/index.md`, the page of the group.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// ## Example.
pub mod example {
    use cgp::extra::handler::{
        CanHandle, Computer, ComputerComponent, HandlerComponent, PipeHandlers, PromoteComputer,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_computer]
    pub async fn read_sensor(path: String) -> Result<String, anyhow::Error> {
        Ok(tokio::fs::read_to_string(path).await?)
    }

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

    #[cgp_impl(new Calibrate)]
    impl<Code> Computer<Code, f64> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Code>, celsius: f64, #[implicit] offset: f64) -> f64 {
            celsius + offset
        }
    }

    #[derive(HasField)]
    pub struct Station {
        pub offset: f64,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerComponent:
                PipeHandlers<Product![ReadSensor, ParseCelsius, PromoteComputer<Calibrate>]>,
        }
    }

    pub async fn measure(station: &Station, path: String) -> Result<f64, anyhow::Error> {
        station.handle(PhantomData::<()>, path).await
    }

    #[tokio::test]
    async fn the_reading_is_corrected() {
        let station = Station { offset: 0.5 };
        let path = std::env::temp_dir().join("cgp-website-combinators-index");
        std::fs::write(&path, "21.5\n").unwrap();
        let path = path.to_str().unwrap().to_owned();

        assert_eq!(measure(&station, path.clone()).await.unwrap(), 22.0);

        std::fs::write(&path, "warm").unwrap();

        assert_eq!(
            measure(&station, path).await.unwrap_err().to_string(),
            "invalid float literal"
        );
        assert!(measure(&station, "/no/such/file".to_owned()).await.is_err());
    }
}

/// ## Bundles and single promotions: the first three rows of the table. The other rows are on the
/// pages of the promotions.
pub mod single_promotions {
    use cgp::extra::handler::{
        AsyncComputerComponent, HandlerComponent, Promote, PromoteAsync, TryComputerComponent,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::Calibrate;

    #[derive(HasField)]
    pub struct App {
        pub offset: f64,
    }

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.TryComputerComponent: Promote<Calibrate>,
            @cgp.extra.handler.AsyncComputerComponent: PromoteAsync<Calibrate>,
            @cgp.extra.handler.HandlerComponent: PromoteAsync<Promote<Calibrate>>,
        }
    }

    check_components! {
        App {
            [TryComputerComponent, AsyncComputerComponent, HandlerComponent]: ((), f64),
        }
    }
}
