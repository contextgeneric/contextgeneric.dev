//! Code from `docs/reference/extensible-data/builder-traits/update_field.md` — *`UpdateField`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::IsOptional;
    use cgp::core::field::traits::UpdateField;
    use cgp::prelude::*;

    pub fn unset_host<Partial>(partial: Partial) -> Partial::Output
    where
        Partial: UpdateField<Symbol!("host"), IsOptional, Mapper = IsOptional>,
    {
        let (_old, partial) = partial.update_field(PhantomData, None);

        partial
    }

    use cgp::extra::field::impls::{FinalizeOptional, HasOptionalBuilder, SetOptional};

    #[derive(CgpData)]
    pub struct Login {
        pub host: String,
        pub user: String,
    }

    #[test]
    fn the_host_is_missing_again() {
        let login = Login::optional_builder().set(PhantomData::<Symbol!("host")>, "a".to_owned());
        let Err(error) = unset_host(login).finalize_optional() else {
            panic!("the host is unset")
        };

        assert_eq!(error.name, "host");
    }
}

/// ## Errors: the call that names the state, with the three things that it holds.
pub mod errors {
    use cgp::core::field::impls::{IsNothing, IsPresent};
    use cgp::core::field::traits::{HasBuilder, UpdateField};
    use cgp::prelude::*;

    #[derive(HasFields, BuildField)]
    pub struct Person {
        pub first_name: String,
        pub last_name: String,
    }

    #[test]
    fn a_field_goes_both_ways() {
        let (old, partial) = UpdateField::<Symbol!("first_name"), IsPresent>::update_field(
            Person::builder(),
            PhantomData,
            "Ada".to_owned(),
        );
        let (taken, _partial) =
            UpdateField::<Symbol!("first_name"), IsNothing>::update_field(partial, PhantomData, ());

        assert_eq!(old, ());
        assert_eq!(taken, "Ada");
    }
}
