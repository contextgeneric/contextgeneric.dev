//! Code from `docs/reference/extensible-data/shapes/derive_cgp_record.md` — *`#[derive(CgpRecord)]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/derives/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[derive(CgpRecord)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    pub fn ada() -> Person {
        Person::builder()
            .build_field(PhantomData::<Symbol!("first_name")>, "Ada".to_owned())
            .build_field(PhantomData::<Symbol!("last_name")>, "Lovelace".to_owned())
            .finalize_build()
    }

    #[test]
    fn the_record_is_built() {
        let person = ada();

        assert_eq!(person.first_name, "Ada");
        assert_eq!(person.last_name, "Lovelace");
    }
}
