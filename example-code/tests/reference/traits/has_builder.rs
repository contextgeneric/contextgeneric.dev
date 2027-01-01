//! Code from `docs/reference/extensible-data/builder-traits/has_builder.md` — *`HasBuilder`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[derive(BuildField)]
    pub struct Tag {
        pub name: String,
    }

    pub fn named<Target, Partial>(name: String) -> Target
    where
        Target: HasBuilder,
        Target::Builder: BuildField<Symbol!("name"), Value = String, Output = Partial>,
        Partial: FinalizeBuild<Target = Target>,
    {
        Target::builder()
            .build_field(PhantomData, name)
            .finalize_build()
    }

    pub fn rust_tag() -> Tag {
        named("rust".to_owned())
    }

    #[test]
    fn the_tag_has_its_name() {
        assert_eq!(rust_tag().name, "rust");
    }
}

/// ## Forms: a struct without fields, and a `builder` of the type itself.
pub mod forms {
    use cgp::core::field::traits::{FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[derive(BuildField)]
    pub struct Unit;

    #[derive(BuildField)]
    pub struct Note {
        pub text: String,
    }

    impl Note {
        pub fn builder() -> &'static str {
            "my own"
        }
    }

    #[test]
    fn both_functions_can_be_called() {
        let Unit = Unit::builder().finalize_build();

        assert_eq!(Note::builder(), "my own");
        <Note as HasBuilder>::builder();
    }
}
