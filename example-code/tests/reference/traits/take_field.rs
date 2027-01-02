//! Code from `docs/reference/extensible-data/builder-traits/take_field.md` — *`TakeField`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{BuildField, FinalizeBuild, IntoBuilder, TakeField};
    use cgp::prelude::*;

    #[derive(BuildField)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    pub fn shout(person: Person) -> Person {
        let (first_name, rest) = person
            .into_builder()
            .take_field(PhantomData::<Symbol!("first_name")>);

        rest.build_field(
            PhantomData::<Symbol!("first_name")>,
            first_name.to_uppercase(),
        )
        .finalize_build()
    }

    #[test]
    fn the_first_name_is_in_capitals() {
        assert_eq!(
            shout(Person {
                first_name: "Ada".to_owned(),
                last_name: "Byron".to_owned()
            })
            .first_name,
            "ADA"
        );
    }
}
