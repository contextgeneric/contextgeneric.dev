//! Code from `docs/reference/extensible-data/builder-traits/finalize_build.md` — *`FinalizeBuild`*.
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

    pub fn finish_all<Partial>(partials: Vec<Partial>) -> Vec<Partial::Target>
    where
        Partial: FinalizeBuild,
    {
        partials.into_iter().map(Partial::finalize_build).collect()
    }

    pub fn family(first_names: Vec<String>, last_name: &str) -> Vec<Person> {
        let partials = first_names.into_iter().map(|first_name| {
            Person::builder()
                .build_field(PhantomData::<Symbol!("first_name")>, first_name)
                .build_field(PhantomData::<Symbol!("last_name")>, last_name.to_owned())
        });

        finish_all(partials.collect())
    }

    #[test]
    fn the_family_is_finished() {
        let family = family(vec!["Ada".to_owned(), "Byron".to_owned()], "King");

        assert_eq!(family[1].first_name, "Byron");
        assert_eq!(family[0].last_name, "King");
    }
}
