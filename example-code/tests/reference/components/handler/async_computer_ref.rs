//! Code from `docs/reference/handlers/components/async_computer_ref.md` — *`AsyncComputerRef`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{AsyncComputerRef, AsyncComputerRefComponent, CanComputeAsyncRef};
    use cgp::prelude::*;
    use tokio::sync::mpsc::Sender;

    #[cgp_impl(new SendLine)]
    impl<Code> AsyncComputerRef<Code, str> {
        type Output = bool;

        async fn compute_async_ref(
            &self,
            _code: PhantomData<Code>,
            line: &str,
            #[implicit] display: &Sender<String>,
        ) -> bool {
            display.send(line.to_owned()).await.is_ok()
        }
    }

    #[derive(HasField)]
    pub struct Station {
        pub display: Sender<String>,
    }

    delegate_components! {
        Station {
            namespace DefaultNamespace;

            @cgp.extra.handler.AsyncComputerRefComponent: SendLine,
        }
    }

    pub async fn show(station: &Station, line: &str) -> bool {
        station.compute_async_ref(PhantomData::<()>, line).await
    }

    #[tokio::test]
    async fn the_display_gets_the_line() {
        let (display, mut lines) = tokio::sync::mpsc::channel(1);
        let station = Station { display };

        assert!(show(&station, "70.7°").await);
        assert_eq!(lines.recv().await.as_deref(), Some("70.7°"));

        drop(lines);

        assert!(!show(&station, "70.7°").await);
    }
}
