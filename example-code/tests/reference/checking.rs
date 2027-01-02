//! Code from `docs/reference/checking/index.md`, the page of the group.

/// The example, with the check.
pub mod example {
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

    check_components! {
        Person {
            GreeterComponent,
        }
    }

    #[test]
    fn the_person_greets() {
        assert_eq!(
            Person {
                name: "Ada".to_owned()
            }
            .greet(),
            "Hello, Ada!"
        );
    }
}

/// ## Rules for the group: a component behind `open` is checked by its key.
pub mod a_component_behind_open {
    use cgp::prelude::*;

    pub struct Rectangle;

    pub struct Circle;

    pub struct Triangle;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea<Shape> {
        fn area(&self, shape: &Shape) -> f64;
    }

    pub struct CircleArea;

    #[cgp_impl(CircleArea)]
    impl<Shape> AreaCalculator<Shape> {
        fn area(&self, _shape: &Shape) -> f64 {
            1.0
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open AreaCalculatorComponent;

            @AreaCalculatorComponent.Circle: CircleArea,
        }
    }

    check_components! {
        App {
            AreaCalculatorComponent: Circle,
        }
    }
}

/// ## When to use it: a type that implements the trait itself works, and is left out of a check.
pub mod a_type_that_implements_the_trait_itself {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    pub struct Person;

    impl CanGreet for Person {
        fn greet(&self) -> String {
            "Hi!".to_owned()
        }
    }

    #[test]
    fn the_trait_works() {
        assert_eq!(Person.greet(), "Hi!");
    }
}
