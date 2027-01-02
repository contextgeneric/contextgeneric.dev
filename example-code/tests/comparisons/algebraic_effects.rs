//! Code from `docs/comparisons/algebraic-effects.md` — *Algebraic effects and handlers*.

/// ## Operations and their implementations
pub mod operations_and_their_implementations {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self);
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) {
            println!("Hello!");
        }
    }

    pub struct App;

    delegate_components! { App { GreeterComponent: GreetHello } }

    mod check_app {
        use super::*;
        check_components! { App { GreeterComponent } }
    }
}

/// ## Environment values from fields
pub mod environment_values_from_fields {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn greet(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }

    #[derive(HasField)]
    pub struct App {
        pub name: String,
    }

    #[test]
    fn the_context_supplies_the_value() {
        let app = App {
            name: "World".to_owned(),
        };
        assert_eq!(app.greet(), "Hello, World!");
    }
}

/// ## Raising errors
/// ## Checking provider dependencies
/// ## Configuring abstract types through the same wiring
pub mod raising_errors {
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowError;

    #[cgp_component(Loader)]
    #[use_type(HasErrorType.Error)]
    pub trait CanLoad {
        fn load(&self, path: &str) -> Result<String, Error>;
    }

    #[cgp_impl(new LoadOrFail)]
    #[handle_error]
    impl Loader {
        fn load(&self, path: &str) -> Result<String, Error> {
            if path.is_empty() {
                return Err(raise_error!("empty path"));
            }

            Ok(format!("contents of {path}"))
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
            LoaderComponent: LoadOrFail,
        }
    }

    mod check_app {
        use super::*;
        check_components! {
            App {
                LoaderComponent,
            }
        }
    }

    #[test]
    fn raise_error_returns_a_value_and_the_question_mark_does_the_abort() {
        fn load_two(app: &App) -> anyhow::Result<String> {
            app.load("")?;
            app.load("config.toml")
        }

        assert_eq!(App.load("config.toml").unwrap(), "contents of config.toml");
        assert_eq!(load_two(&App).unwrap_err().to_string(), "empty path");
    }

    #[test]
    fn the_same_entry_fixes_the_error_type() {
        fn assert_error_type<Context: HasErrorType<Error = anyhow::Error>>() {}
        assert_error_type::<App>();
    }
}
