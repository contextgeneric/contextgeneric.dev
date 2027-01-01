//! Code from `docs/reference/extensible-data/builder-traits/into_builder.md` — *`IntoBuilder`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{BuildField, FinalizeBuild, IntoBuilder, TakeField};
    use cgp::prelude::*;

    #[derive(BuildField)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    pub fn rename(person: Person, last_name: String) -> Person {
        let (_old, rest) = person
            .into_builder()
            .take_field(PhantomData::<Symbol!("last_name")>);

        rest.build_field(PhantomData::<Symbol!("last_name")>, last_name)
            .finalize_build()
    }

    #[test]
    fn the_last_name_is_replaced() {
        let person = rename(
            Person {
                first_name: "Ada".to_owned(),
                last_name: "Byron".to_owned(),
            },
            "Lovelace".to_owned(),
        );

        assert_eq!(person.first_name, "Ada");
        assert_eq!(person.last_name, "Lovelace");
    }
}
