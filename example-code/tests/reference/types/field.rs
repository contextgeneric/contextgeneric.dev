//! Code from `docs/reference/type-level/field.md` — *`Field`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/types/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::ToFields;
    use cgp::core::field::types::{Cons, Field, Nil};
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Person {
        pub name: String,
        pub age: u8,
    }

    pub fn age(person: Person) -> u8 {
        let Cons(_name, Cons(age, Nil)) = person.to_fields();
        let age: Field<Symbol!("age"), u8> = age;

        age.value
    }

    #[test]
    fn the_age_is_found() {
        assert_eq!(
            age(Person {
                name: "Ada".to_owned(),
                age: 36
            }),
            36
        );
    }
}

/// ## Forms: build, compare, and print.
pub mod forms {
    use cgp::core::field::types::Field;
    use cgp::prelude::*;

    #[test]
    fn a_field_is_its_value() {
        let text = "Ada".to_owned();
        let name: Field<Symbol!("name"), String> = text.into();

        assert_eq!(name.value, "Ada");
        assert_eq!(name, Field::from("Ada".to_owned()));
        assert_eq!(format!("{name:?}"), "\"Ada\"");
        assert_eq!(size_of_val(&name), size_of::<String>());
    }
}
