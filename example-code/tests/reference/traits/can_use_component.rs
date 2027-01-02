//! Code from `docs/reference/checking/can_use_component.md` — *`CanUseComponent`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::component::CanUseComponent;
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Hello, {name}!")
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    delegate_components! {
        Person {
            GreeterComponent: GreetHello,
        }
    }

    pub fn assert_wiring()
    where
        Person: CanUseComponent<GreeterComponent>,
    {
    }

    #[test]
    fn the_bound_holds() {
        assert_wiring();
        assert_eq!(
            Person {
                name: "Ada".to_owned()
            }
            .greet(),
            "Hello, Ada!"
        );
    }
}
