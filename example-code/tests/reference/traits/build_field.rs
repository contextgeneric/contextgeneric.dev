//! Code from `docs/reference/extensible-data/builder-traits/build_field.md` — *`BuildField`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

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
            .build_field(PhantomData::<Symbol!("last_name")>, last_name)
            .build_field(PhantomData::<Symbol!("first_name")>, first_name)
            .finalize_build()
    }

    #[test]
    fn both_names_are_set() {
        let ada = person("Ada".to_owned(), "Lovelace".to_owned());

        assert_eq!(ada.first_name, "Ada");
        assert_eq!(ada.last_name, "Lovelace");
    }
}
