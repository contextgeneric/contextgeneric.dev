//! Code from `docs/reference/namespaces/default_namespace.md` — *`DefaultNamespace`*.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_component(Greeter)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            @app.GreeterComponent: GreetHello,
        }
    }

    check_components! {
        App {
            GreeterComponent,
            cgp::core::error::ErrorTypeProviderComponent,
        }
    }

    #[test]
    fn the_app_greets() {
        assert_eq!(App.greet(), "Hello!");
    }
}
