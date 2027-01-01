//! Code from `docs/reference/extensible-data/optional-fields/transform_map_default.md` — *`TransformMapDefault`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::IsPresent;
    use cgp::core::field::traits::TransformMapFields;
    use cgp::extra::field::impls::TransformMapDefault;

    pub fn fill<Partial>(partial: Partial) -> Partial::Output
    where
        Partial: TransformMapFields<TransformMapDefault, IsPresent>,
    {
        partial.transform_map_fields()
    }

    use cgp::core::field::traits::{BuildField, FinalizeBuild, HasBuilder};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Login {
        pub host: String,
        pub user: String,
    }

    #[test]
    fn the_user_is_filled() {
        let login =
            fill(Login::builder().build_field(PhantomData::<Symbol!("host")>, "a".to_owned()))
                .finalize_build();

        assert_eq!(login.host, "a");
        assert_eq!(login.user, "");
    }
}
