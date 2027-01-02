//! Code from `docs/reference/dependencies/extend.md` — *`#[extend]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[cgp_fn]
    #[extend(HasName)]
    pub fn greeting(&self) -> String {
        format!("Hello, {}!", self.name())
    }

    fn print_greeting<T: Greeting>(person: &T) {
        println!("{} ({})", person.greeting(), person.name());
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    #[test]
    fn the_caller_gets_both_traits() {
        let person = Person { name: "Ada".to_owned() };
        print_greeting(&person);
        assert_eq!(person.greeting(), "Hello, Ada!");
    }
}

/// The component of ## Forms, and the other macros that the page names.
pub mod forms {
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[cgp_component(Greeter)]
    #[extend(HasName)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    #[uses(HasName)]
    impl Greeter {
        fn greet(&self) -> String {
            format!("Hello, {}!", self.name())
        }
    }

    #[cgp_type]
    #[extend(HasName)]
    pub trait HasTitleType {
        type Title;
    }

    #[cgp_auto_getter]
    #[extend(HasName)]
    pub trait HasAge {
        fn age(&self) -> u8;
    }

    #[cgp_getter]
    #[extend(HasName)]
    pub trait HasHeight {
        fn height(&self) -> u8;
    }

    #[cgp_module]
    #[extend(HasName)]
    pub mod letters {
        use super::HasName;

        pub fn salutation(&self) -> String {
            format!("Dear {},", self.name())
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

    check_components! {
        Person {
            GreeterComponent,
        }
    }

    #[test]
    fn the_provider_greets() {
        let person = Person { name: "Ada".to_owned() };
        assert_eq!(person.greet(), "Hello, Ada!");
        assert_eq!(person.salutation(), "Dear Ada,");
    }
}
