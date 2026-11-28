//! Code from `docs/comparisons/dynamic-dispatch.md` — *Dynamic dispatch, dynamic typing, and
//! prototypal inheritance*.
//!
//! The page's foreign snippets (C++, JavaScript, Python, Go, Haskell, Julia) were run separately
//! against the toolchains its Sources name; this file holds the Rust and CGP code.

/// ## A tag and a match
pub mod a_tag_and_a_match {
    pub enum Table {
        MyTable,
        OtherTable,
    }

    impl Table {
        pub fn foo_value(&self) -> &'static str {
            match self {
                Table::MyTable => "Bar",
                Table::OtherTable => "Qux",
            }
        }
    }

    #[test]
    fn the_match_chooses_at_runtime() {
        let tables = [Table::MyTable, Table::OtherTable];
        assert_eq!(tables.map(|table| table.foo_value()), ["Bar", "Qux"]);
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
    pub trait HasStaticStringFor<Key> {
        fn static_string(&self) -> &'static str;
    }

    pub struct FooKey;
    pub struct MyTable;
    pub struct OtherTable;

    impl HasStaticStringFor<FooKey> for MyTable {
        fn static_string(&self) -> &'static str {
            "Bar"
        }
    }

    impl HasStaticStringFor<FooKey> for OtherTable {
        fn static_string(&self) -> &'static str {
            "Qux"
        }
    }

    #[test]
    fn each_table_reads_its_vtable() {
        let tables: Vec<Box<dyn HasStaticStringFor<FooKey>>> = vec![Box::new(MyTable), Box::new(OtherTable)];
        let answers: Vec<&str> = tables.iter().map(|table| table.static_string()).collect();
        assert_eq!(answers, ["Bar", "Qux"]);
        assert_eq!(size_of::<&dyn HasStaticStringFor<FooKey>>(), 2 * size_of::<usize>());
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

/// ## A table on the context
pub mod a_table_on_the_context {
    use cgp::prelude::*;

    #[cgp_component(AreaCalculator)]
    pub trait CanCalculateArea {
        fn area(&self) -> f64;
    }

    #[cgp_impl(new RectangleArea)]
    impl AreaCalculator {
        fn area(&self, #[implicit] width: f64, #[implicit] height: f64) -> f64 {
            width * height
        }
    }

    #[derive(HasField)]
    pub struct Rectangle {
        pub width: f64,
        pub height: f64,
    }

    delegate_components! {
        Rectangle {
            AreaCalculatorComponent: RectangleArea,
        }
    }

    mod check_rectangle {
        use super::*;
        check_components! { Rectangle { AreaCalculatorComponent } }
    }

    #[test]
    fn the_entry_selects_the_provider() {
        let rectangle = Rectangle { width: 3.0, height: 4.0 };
        assert_eq!(rectangle.area(), 12.0);
    }
}

/// ## A chain walked by the compiler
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
