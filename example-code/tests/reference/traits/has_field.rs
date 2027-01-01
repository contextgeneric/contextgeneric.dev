//! Code from `docs/reference/fields/has_field.md` — *`HasField`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page, and ### Reading through a pointer.
pub mod example {
    use std::ops::Deref;
    use std::sync::{Arc, Mutex};

    use cgp::core::field::traits::HasField;
    use cgp::prelude::*;

    fn print_name<T>(value: &T)
    where
        T: HasField<Symbol!("name"), Value = String>,
    {
        println!("{}", value.get_field(PhantomData::<Symbol!("name")>));
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    // The wrapper of the page's text, with a field of another name.
    #[derive(HasField)]
    pub struct Employee {
        pub person: Person,
        pub team: String,
    }

    impl Deref for Employee {
        type Target = Person;

        fn deref(&self) -> &Person {
            &self.person
        }
    }

    #[test]
    fn each_pointer_has_the_field() {
        let person = || Person { name: "Ada".to_owned() };
        print_name(&person());
        print_name(&Box::new(person()));
        print_name(&Arc::new(person()));
        print_name(&Mutex::new(person()).lock().unwrap());
        print_name(&Employee { person: person(), team: "Tools".to_owned() });
    }
}
