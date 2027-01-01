//! Code from `docs/reference/extensible-data/shapes/derive_build_field.md` — *`#[derive(BuildField)]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/derives/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[derive(BuildField)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    pub fn person(first_name: String, last_name: String) -> Person {
        Person::builder()
            .build_field(PhantomData::<Symbol!("first_name")>, first_name)
            .build_field(PhantomData::<Symbol!("last_name")>, last_name)
            .finalize_build()
    }

    #[test]
    fn both_fields_are_set() {
        let ada = person("Ada".to_owned(), "Lovelace".to_owned());

        assert_eq!(ada.first_name, "Ada");
        assert_eq!(ada.last_name, "Lovelace");
    }
}

/// ## Forms: any order, a read of a set field, a tuple struct, and a source.
pub mod forms {
    use cgp::core::field::impls::CanBuildFrom;
    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder, HasField};
    use cgp::core::field::types::Index;
    use cgp::prelude::*;

    use super::example::Person;

    #[derive(BuildField)]
    pub struct Pair(pub u8, pub u16);

    #[derive(HasFields, BuildField)]
    pub struct FirstName {
        pub first_name: String,
    }

    #[test]
    fn a_set_field_can_be_read() {
        let partial = Person::builder()
            .build_field(PhantomData::<Symbol!("last_name")>, "Lovelace".to_owned());

        assert_eq!(
            partial.get_field(PhantomData::<Symbol!("last_name")>),
            "Lovelace"
        );
    }

    #[test]
    fn a_position_is_a_name() {
        let pair = Pair::builder()
            .build_field(PhantomData::<Index<1>>, 2)
            .build_field(PhantomData::<Index<0>>, 1)
            .finalize_build();

        assert_eq!((pair.0, pair.1), (1, 2));
    }

    #[test]
    fn the_target_needs_this_derive_alone() {
        let person = Person::builder()
            .build_from(FirstName {
                first_name: "Ada".to_owned(),
            })
            .build_field(PhantomData::<Symbol!("last_name")>, "Lovelace".to_owned())
            .finalize_build();

        assert_eq!(person.first_name, "Ada");
    }
}
