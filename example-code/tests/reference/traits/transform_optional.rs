//! Code from `docs/reference/extensible-data/optional-fields/transform_optional.md` — *`TransformOptional`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::IsOptional;
    use cgp::core::field::traits::TransformMapFields;
    use cgp::extra::field::impls::TransformOptional;

    pub fn relax<Partial>(partial: Partial) -> Partial::Output
    where
        Partial: TransformMapFields<TransformOptional, IsOptional>,
    {
        partial.transform_map_fields()
    }

    use cgp::core::field::traits::{BuildField, HasBuilder};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Login {
        pub host: String,
        pub user: String,
    }

    #[test]
    fn each_field_is_an_option() {
        let login =
            relax(Login::builder().build_field(PhantomData::<Symbol!("host")>, "a".to_owned()));

        assert_eq!(login.host.as_deref(), Some("a"));
        assert_eq!(login.user, None);
    }
}
