//! Code from `docs/reference/wiring/use_default.md` — *`UseDefault`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page, with the impl for a single type.
pub mod example {
    use cgp::core::component::UseDefault;
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    #[cgp_impl(UseDefault)]
    impl Greeter {}

    pub struct App;

    delegate_components! {
        App {
            GreeterComponent: UseDefault,
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }

    pub struct Single;

    impl CanGreet for Single {}

    #[test]
    fn both_types_have_the_default() {
        assert_eq!(App.greet(), "Hello!");
        assert_eq!(Single.greet(), "Hello!");
    }
}

/// ## Forms: a default method that calls another trait.
pub mod a_default_with_a_dependency {
    use cgp::core::component::UseDefault;
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[cgp_component(Greeter)]
    #[extend(HasName)]
    pub trait CanGreet {
        fn greet(&self) -> String {
            format!("Hello, {}!", self.name())
        }
    }

    #[cgp_impl(UseDefault)]
    #[uses(HasName)]
    impl Greeter {}

    #[derive(HasField)]
    pub struct App {
        pub name: String,
    }

    delegate_components! {
        App {
            GreeterComponent: UseDefault,
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }

    #[test]
    fn the_default_reads_the_name() {
        assert_eq!(
            App {
                name: "Ada".to_owned()
            }
            .greet(),
            "Hello, Ada!"
        );
    }
}
