//! Code from `docs/comparisons/dynamic-dispatch.md` — *Dynamic dispatch, dynamic typing, and
//! prototypal inheritance*.
//!
//! The page's foreign snippets (C++, JavaScript, Python, Go, Haskell, Julia) were run separately
//! against the toolchains its Sources name; this file holds the Rust and CGP code.

/// ## A tag and a match
pub mod a_tag_and_a_match {
    pub enum Object {
        Bar,
        Baz,
    }

    impl Object {
        pub fn describe(&self) -> &'static str {
            match self {
                Object::Bar => "Bar",
                Object::Baz => "Baz",
            }
        }
    }

    #[test]
    fn the_match_chooses_at_runtime() {
        let objects = [Object::Bar, Object::Baz];
        assert_eq!(objects.map(|object| object.describe()), ["Bar", "Baz"]);
    }
}

/// ## Tables of function pointers
///
/// A receiverless method and an unfixed associated type are rejected for trait objects:
///
/// Rejected snippets — trybuild fixtures
/// `tests/compile_fail/comparisons/dynamic_dispatch_tables_of_function_pointers_1.rs` (`E0038`) and `_2.rs`
/// (`E0191`).
pub mod tables_of_function_pointers {
    pub trait Describe {
        fn describe(&self) -> &'static str;
    }

    pub struct Bar;
    pub struct Parent {
        pub proto: Bar,
    }

    impl Describe for Bar {
        fn describe(&self) -> &'static str {
            "Bar"
        }
    }

    impl Describe for Parent {
        fn describe(&self) -> &'static str {
            self.proto.describe() // forwarded by hand
        }
    }

    #[test]
    fn each_object_reads_its_vtable() {
        let objects: Vec<Box<dyn Describe>> = vec![Box::new(Bar), Box::new(Parent { proto: Bar })];
        let described: Vec<&str> = objects.iter().map(|object| object.describe()).collect();
        assert_eq!(described, ["Bar", "Bar"]);
        assert_eq!(size_of::<&dyn Describe>(), 2 * size_of::<usize>());
    }
}

/// ## Calls on a generic receiver
pub mod calls_on_a_generic_receiver {
    use cgp::prelude::*;

    #[cgp_auto_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[cgp_component(Greeter)]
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

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    delegate_components! { Person { GreeterComponent: GreetHello } }

    mod check_person {
        use super::*;
        check_components! { Person { GreeterComponent } }
    }

    #[test]
    fn the_context_answers_the_call() {
        let person = Person {
            name: "Ada".to_owned(),
        };
        assert_eq!(person.greet(), "Hello, Ada!");
    }
}

/// ## A prototype chain walked by the compiler
/// ## Choosing types too
pub mod a_prototype_chain_walked_by_the_compiler {
    use cgp::core::error::ErrorTypeProviderComponent;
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

    delegate_components! {
        new Defaults {
            GreeterComponent: GreetHello,
            ErrorTypeProviderComponent: UseType<String>,
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    delegate_components! {
        Person {
            [GreeterComponent, ErrorTypeProviderComponent]: Defaults,
        }
    }

    mod check_person {
        use super::*;
        check_components! {
            Person {
                GreeterComponent,
                ErrorTypeProviderComponent,
            }
        }
    }

    fn error_is_string<Context: HasErrorType<Error = String>>() {}

    #[test]
    fn the_chain_keeps_the_context_and_chooses_the_type() {
        let person = Person {
            name: "Ada".to_owned(),
        };
        // `GreetHello` reads `name` from `Person`, not from `Defaults`.
        assert_eq!(person.greet(), "Hello, Ada!");
        error_is_string::<Person>();
    }
}

/// ## Namespaces and inheritance
pub mod namespaces_and_inheritance {
    use cgp::prelude::*;

    cgp_namespace! { new AppNamespace {} }

    #[cgp_component(Greeter)]
    #[prefix(@app in AppNamespace)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_component(Farewell)]
    #[prefix(@app in AppNamespace)]
    pub trait CanSayGoodbye {
        fn goodbye(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    #[cgp_impl(new GreetQuietly)]
    impl Greeter {
        fn greet(&self) -> String {
            "hello".to_owned()
        }
    }

    #[cgp_impl(new SayGoodbye)]
    impl Farewell {
        fn goodbye(&self) -> String {
            "Goodbye!".to_owned()
        }
    }

    // The shared prototype: it binds the farewell and leaves the greeting path open.
    cgp_namespace! {
        new AppDefaults: AppNamespace {
            @app.FarewellComponent: SayGoodbye,
        }
    }

    pub struct AppA;

    delegate_components! {
        AppA {
            namespace AppDefaults;         // inherit every wiring the namespace binds

            @app.GreeterComponent: GreetHello,   // fill a slot the namespace leaves open
        }
    }

    // A child namespace may bind an open path; it may not redefine a bound one.
    cgp_namespace! {
        new QuietDefaults: AppDefaults {
            @app.GreeterComponent: GreetQuietly,
        }
    }

    pub struct AppB;

    delegate_components! {
        AppB {
            namespace QuietDefaults;
        }
    }

    mod check_app_a {
        use super::*;
        check_components! { AppA { GreeterComponent, FarewellComponent } }
    }

    mod check_app_b {
        use super::*;
        check_components! { AppB { GreeterComponent, FarewellComponent } }
    }

    #[test]
    fn the_chain_is_walked_by_the_type_checker() {
        assert_eq!(AppA.greet(), "Hello!");
        assert_eq!(AppA.goodbye(), "Goodbye!");
        assert_eq!(AppB.greet(), "hello");
        assert_eq!(AppB.goodbye(), "Goodbye!");
    }
}
