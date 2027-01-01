//! Code from `docs/reference/handlers/components/async_computer.md` — *`AsyncComputer`*.

/// The example at the top of the page.
pub mod example {
    use core::time::Duration;

    use cgp::extra::handler::{AsyncComputer, AsyncComputerComponent, CanComputeAsync};
    use cgp::prelude::*;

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

            @cgp.extra.handler.AsyncComputerComponent: Throttle,
        }
    }

    pub async fn pass_on(station: &Station, celsius: f64) -> f64 {
        station.compute_async(PhantomData::<()>, celsius).await
    }

    #[tokio::test]
    async fn the_reading_comes_later() {
        let station = Station {
            pause: Duration::from_millis(20),
        };
        let start = std::time::Instant::now();

        assert_eq!(pass_on(&station, 21.5).await, 21.5);
        assert!(start.elapsed() >= Duration::from_millis(20));
    }
}

/// ## Forms: an `async fn`, a `Computer`, and a field.
pub mod forms {
    use cgp::core::field::impls::UseField;
    use cgp::extra::handler::{AsyncComputerComponent, CanComputeAsync, PromoteAsync};
    use cgp::prelude::*;

    use crate::reference::components::handler::computer::example::ToFahrenheit;

    #[cgp_computer]
    pub async fn wait(input: u8) -> u8 {
        tokio::task::yield_now().await;
        input
    }

    pub struct Inner;

    delegate_components! {
        Inner {
            namespace DefaultNamespace;

            @cgp.extra.handler.AsyncComputerComponent.<Code> Code.u8: Wait,
            @cgp.extra.handler.AsyncComputerComponent.<Code> Code.f64: PromoteAsync<ToFahrenheit>,
        }
    }

    #[derive(HasField)]
    pub struct Outer {
        pub inner: Inner,
    }

    delegate_components! {
        Outer {
            namespace DefaultNamespace;

            @cgp.extra.handler.AsyncComputerComponent: UseField<Symbol!("inner")>,
        }
    }

    #[tokio::test]
    async fn each_source_serves() {
        let outer = Outer { inner: Inner };

        assert_eq!(outer.compute_async(PhantomData::<()>, 1u8).await, 1);
        assert_eq!(outer.compute_async(PhantomData::<()>, 0.0).await, 32.0);
    }
}
