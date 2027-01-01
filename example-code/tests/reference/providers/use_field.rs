//! Code from `docs/reference/fields/use_field.md` — *`UseField`*.

/// The example at the top of the page, and the other places of ## Forms.
pub mod example {
    use cgp::core::field::impls::UseField;
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn greeting(
        &self,
        #[implicit(UseField<Symbol!("first_name")>)] name: &String,
    ) -> String {
        format!("Hello, {name}!")
    }

    use cgp::core::field::impls::{CopyField, WithField};

    #[cgp_fn]
    pub fn age(&self, #[implicit(CopyField<UseField<Symbol!("age_in_years")>>)] age: u8) -> u8 {
        age
    }

    #[cgp_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    #[derive(HasField)]
    pub struct Person {
        pub first_name: String,
        pub age_in_years: u8,
        pub width: f64,
    }

    delegate_components! {
        Person {
            NameGetterComponent: UseField<Symbol!("first_name")>,
            ScalarTypeProviderComponent: WithField<Symbol!("width")>,
        }
    }

    check_components! {
        Person {
            NameGetterComponent,
            ScalarTypeProviderComponent,
        }
    }

    #[test]
    fn each_place_reads_the_field() {
        let person = Person { first_name: "Ada".to_owned(), age_in_years: 36, width: 1.0 };
        assert_eq!(person.greeting(), "Hello, Ada!");
        assert_eq!((person.age(), person.name()), (36, "Ada"));
        let width: <Person as HasScalarType>::Scalar = person.width;
        assert_eq!(width, 1.0);
    }
}
