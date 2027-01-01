//! Code from `docs/comparisons/dynamic-dispatch.md` — *Dynamic dispatch, dynamic typing, and
//! prototypal inheritance*.
//!
//! The page's foreign snippets (JavaScript, Python, Java, Go) were run separately against the
//! toolchains its Sources name; this file holds the Rust and CGP code.

/// ## Method tables
pub mod method_tables {
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    pub struct Person {
        pub name: String,
    }

    pub struct FormalPerson {
        pub salutation: String,
        pub last_name: String,
    }

    impl CanGreet for Person {
        fn greet(&self) -> String {
            format!("Hello, {}!", self.name)
        }
    }

    impl CanGreet for FormalPerson {
        fn greet(&self) -> String {
            format!("Good day, {} {}.", self.salutation, self.last_name)
        }
    }

    #[test]
    fn each_value_calls_through_its_vtable() {
        let person: &dyn CanGreet = &Person { name: "Ada".into() };
        let formal_person: &dyn CanGreet = &FormalPerson {
            salutation: "Dr.".into(),
            last_name: "Lovelace".into(),
        };

        assert_eq!(person.greet(), "Hello, Ada!");
        assert_eq!(formal_person.greet(), "Good day, Dr. Lovelace.");
        assert_eq!(size_of::<&dyn CanGreet>(), 2 * size_of::<usize>());
    }
}

/// ## Calls on a generic receiver
/// ## A table on the context
///
/// One program: the component and its providers, then the contexts that wire them.
///
/// Rejected snippets — trybuild fixtures
/// `tests/compile_fail/comparisons/dynamic_dispatch_a_table_on_the_context_1.rs` (the wrong greeter)
/// and `_2.rs` (the missing entry).
pub mod a_table_on_the_context {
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

    #[cgp_impl(new GreetFormally)]
    impl Greeter {
        fn greet(&self, #[implicit] salutation: &str, #[implicit] last_name: &str) -> String {
            format!("Good day, {salutation} {last_name}.")
        }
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

    #[derive(HasField)]
    pub struct FormalPerson {
        pub salutation: String,
        pub last_name: String,
    }

    #[derive(HasField)]
    pub struct FormalPersonWithEmail {
        pub salutation: String,
        pub last_name: String,
        pub email: String,
    }

    #[derive(HasField)]
    pub struct Member {
        pub name: String,
        pub salutation: String,
        pub last_name: String,
    }

    delegate_components! { Person                { GreeterComponent: GreetHello } }
    delegate_components! { PersonWithAge         { GreeterComponent: GreetHello } }
    delegate_components! { FormalPerson          { GreeterComponent: GreetFormally } }
    delegate_components! { FormalPersonWithEmail { GreeterComponent: GreetFormally } }
    delegate_components! { Member                { GreeterComponent: GreetFormally } } // either would do

    check_components! { Person { GreeterComponent } }
    check_components! { PersonWithAge { GreeterComponent } }
    check_components! { FormalPerson { GreeterComponent } }
    check_components! { FormalPersonWithEmail { GreeterComponent } }
    check_components! { Member { GreeterComponent } }

    // Not on the page: `Member` has the fields for both providers, which the page's "either would
    // do" claims.
    mod check_member_suits_both {
        use super::*;
        check_components! {
            #[check_providers(GreetHello, GreetFormally)]
            Member { GreeterComponent }
        }
    }

    #[test]
    fn each_context_greets_through_its_entry() {
        let person = Person {
            name: "Ada".to_owned(),
        };
        let formal = FormalPerson {
            salutation: "Dr.".to_owned(),
            last_name: "Lovelace".to_owned(),
        };

        assert_eq!(person.greet(), "Hello, Ada!");
        assert_eq!(formal.greet(), "Good day, Dr. Lovelace.");

        // The extra fields do not matter.
        let with_age = PersonWithAge {
            name: "Bob".to_owned(),
            age: 30,
        };
        let with_email = FormalPersonWithEmail {
            salutation: "Mr.".to_owned(),
            last_name: "Babbage".to_owned(),
            email: "cb@example.com".to_owned(),
        };
        assert_eq!(with_age.greet(), "Hello, Bob!");
        assert_eq!(with_email.greet(), "Good day, Mr. Babbage.");

        // `Member`'s table chose the formal greeter.
        let member = Member {
            name: "Eve".to_owned(),
            salutation: "Ms.".to_owned(),
            last_name: "Moore".to_owned(),
        };
        assert_eq!(member.greet(), "Good day, Ms. Moore.");
    }
}

/// ## A chain walked by the compiler
pub mod a_chain_walked_by_the_compiler {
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
        new PersonPrototype {
            GreeterComponent: GreetHello,
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    delegate_components! {
        Person {
            GreeterComponent: PersonPrototype,
        }
    }

    check_components! { Person { GreeterComponent } }

    #[test]
    fn the_prototype_answers_with_the_context() {
        let person = Person {
            name: "Ada".to_owned(),
        };
        // `GreetHello` reads `name` from `Person`, not from `PersonPrototype`.
        assert_eq!(person.greet(), "Hello, Ada!");
    }
}

/// ## Runtime values inside a context
pub mod runtime_values_inside_a_context {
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

    #[cgp_impl(new GreetFormally)]
    impl Greeter {
        fn greet(&self, #[implicit] salutation: &str, #[implicit] last_name: &str) -> String {
            format!("Good day, {salutation} {last_name}.")
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    #[derive(HasField)]
    pub struct FormalPerson {
        pub salutation: String,
        pub last_name: String,
    }

    delegate_components! { Person       { GreeterComponent: GreetHello } }
    delegate_components! { FormalPerson { GreeterComponent: GreetFormally } }

    check_components! { Person { GreeterComponent } }
    check_components! { FormalPerson { GreeterComponent } }

    #[test]
    fn a_consumer_trait_is_a_trait_object_over_contexts() {
        let contexts: Vec<Box<dyn CanGreet>> = vec![
            Box::new(Person {
                name: "Ada".to_owned(),
            }),
            Box::new(FormalPerson {
                salutation: "Dr.".to_owned(),
                last_name: "Lovelace".to_owned(),
            }),
        ];
        let greetings: Vec<String> = contexts.iter().map(|context| context.greet()).collect();
        assert_eq!(greetings, ["Hello, Ada!", "Good day, Dr. Lovelace."]);
    }
}

/// ## Runtime values inside a context
///
/// The part with a provider in a field. The contexts of the page's earlier parts have no such
/// field, so the program stands in a module of its own.
pub mod a_provider_in_a_field {
    use cgp::core::component::{AsDyn, UseDyn};
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    #[derive_dyn]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self, #[implicit] name: &str) -> String {
            format!("Hello, {name}!")
        }
    }

    #[cgp_impl(new GreetFormally)]
    impl Greeter {
        fn greet(&self, #[implicit] salutation: &str, #[implicit] last_name: &str) -> String {
            format!("Good day, {salutation} {last_name}.")
        }
    }

    #[derive(HasField)]
    pub struct Member {
        pub name: String,
        pub salutation: String,
        pub last_name: String,
        pub greeter: Box<dyn DynGreeter<Member>>,
    }

    delegate_components! {
        Member {
            GreeterComponent: UseDyn<Symbol!("greeter")>,
        }
    }

    check_components! { Member { GreeterComponent } }

    check_components! {
        #[check_trait(CheckMemberGreeters)]
        #[check_providers(GreetHello, GreetFormally)]
        Member { GreeterComponent }
    }

    #[test]
    fn assigning_the_field_replaces_the_greeter() {
        let mut member = Member {
            name: "Ada".to_owned(),
            salutation: "Dr.".to_owned(),
            last_name: "Lovelace".to_owned(),
            greeter: Box::new(AsDyn::<GreetHello>::new()),
        };
        assert_eq!(member.greet(), "Hello, Ada!");

        member.greeter = Box::new(AsDyn::<GreetFormally>::new());
        assert_eq!(member.greet(), "Good day, Dr. Lovelace.");
    }
}
