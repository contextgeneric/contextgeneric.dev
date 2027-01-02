//! Code from `docs/reference/handlers/components/handler.md` — *`Handler`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/components/`.

/// The example at the top of the page.
pub mod example {
    use std::io;

    use cgp::extra::handler::{CanHandle, Handler, HandlerComponent, PipeHandlers};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new ReadSensor)]
    #[handle_error]
    impl<Code> Handler<Code, String> {
        type Output = String;

        async fn handle(&self, _tag: PhantomData<Code>, path: String) -> Result<String, Error> {
            tokio::fs::read_to_string(&path)
                .await
                .raise_and_wrap_error::<io::Error>("cannot read the sensor {path}")
        }
    }

    #[cgp_computer]
    pub fn parse_celsius(text: String) -> Result<f64, anyhow::Error> {
        Ok(text.trim().parse()?)
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerComponent: PipeHandlers<Product![ReadSensor, ParseCelsius]>,
        }
    }

    pub async fn read(path: String) -> Result<f64, anyhow::Error> {
        App.handle(PhantomData::<()>, path).await
    }

    #[tokio::test]
    async fn the_file_is_read_and_parsed() {
        let path = std::env::temp_dir().join("cgp-website-handler-sensor");
        std::fs::write(&path, "21.5\n").unwrap();
        let path = path.to_str().unwrap();

        assert_eq!(read(path.to_owned()).await.unwrap(), 21.5);

        std::fs::remove_file(path).unwrap();
        let error = read(path.to_owned()).await.unwrap_err();

        assert_eq!(error.to_string(), format!("cannot read the sensor {path}"));
    }
}

/// ### A bound for any step.
pub mod a_bound_for_any_step {
    use cgp::extra::handler::{CanHandle, HandlerComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    use super::example::ParseCelsius;

    pub async fn run_all<App, Code>(
        app: &App,
        inputs: Vec<String>,
    ) -> Result<Vec<App::Output>, App::Error>
    where
        App: CanHandle<Code, String>,
    {
        let mut outputs = Vec::new();

        for input in inputs {
            outputs.push(app.handle(PhantomData::<Code>, input).await?);
        }

        Ok(outputs)
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerComponent: ParseCelsius,
        }
    }

    #[tokio::test]
    async fn a_synchronous_step_serves() {
        let texts = vec!["1".to_owned(), "2".to_owned()];

        assert_eq!(run_all::<App, ()>(&App, texts).await.unwrap(), [1.0, 2.0]);
        assert!(
            run_all::<App, ()>(&App, vec!["warm".to_owned()])
                .await
                .is_err()
        );
    }
}

/// ### Spawning a handler: a known context.
pub mod spawning_a_handler {
    use super::example::read;

    #[tokio::test]
    async fn the_future_is_send() {
        let task = tokio::spawn(read("/no/such/file".to_owned()));

        assert!(task.await.unwrap().is_err());
    }
}
