//! Code from `docs/reference/handlers/components/handler_ref.md` — *`HandlerRef`*.

/// The example at the top of the page.
pub mod example {
    use std::io;

    use cgp::extra::handler::{CanHandleRef, HandlerRef, HandlerRefComponent};
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_impl(new ReadSensor)]
    #[handle_error]
    impl<Code> HandlerRef<Code, str> {
        type Output = String;

        async fn handle_ref(&self, _tag: PhantomData<Code>, path: &str) -> Result<String, Error> {
            tokio::fs::read_to_string(path)
                .await
                .raise_and_wrap_error::<io::Error>("cannot read the sensor {path}")
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @cgp.extra.handler.HandlerRefComponent: ReadSensor,
        }
    }

    pub async fn read(path: &str) -> Result<String, anyhow::Error> {
        App.handle_ref(PhantomData::<()>, path).await
    }

    #[tokio::test]
    async fn the_error_has_the_path() {
        let error = read("/no/such/file").await.unwrap_err();

        assert_eq!(error.to_string(), "cannot read the sensor /no/such/file");
    }
}
