//! `docs/tutorials/hello.md`
//!
//! The page builds one `src/main.rs` in steps, so each module below is that file as it stands at
//! the end of the part it names, assembled from the page's blocks. A test runs each `main`.

/// *Greet a person*.
mod greet_a_person {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn greet(&self, #[implicit] name: &str) {
        println!("Hello, {name}!");
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    fn main() {
        let person = Person {
            name: "Alice".to_owned(),
        };

        person.greet();
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Greet another type*.
mod greet_another_type {
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn greet(&self, #[implicit] name: &str) {
        println!("Hello, {name}!");
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    #[derive(HasField)]
    pub struct PersonWithAge {
        pub name: String,
        pub age: u8,
    }

    fn main() {
        let alice = Person {
            name: "Alice".to_owned(),
        };

        alice.greet();

        let bob = PersonWithAge {
            name: "Bob".to_owned(),
            age: 32,
        };

        bob.greet();
    }

    #[test]
    fn main_runs() {
        main();
    }
}

/// *Behind the scenes*: the plain Rust that the macros stand for.
mod behind_the_scenes {
    pub trait HasName {
        fn name(&self) -> &str;
    }

    pub trait Greet {
        fn greet(&self);
    }

    impl<T> Greet for T
    where
        T: HasName,
    {
        fn greet(&self) {
            println!("Hello, {}!", self.name());
        }
    }

    pub struct Person {
        pub name: String,
    }

    impl HasName for Person {
        fn name(&self) -> &str {
            &self.name
        }
    }

    fn main() {
        let person = Person {
            name: "Alice".to_owned(),
        };

        person.greet();
    }

    #[test]
    fn main_runs() {
        main();
    }
}
