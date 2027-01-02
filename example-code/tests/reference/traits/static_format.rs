//! Code from `docs/reference/type-level/static_format.md` — *`StaticFormat`*.

/// The example at the top of the page.
pub mod example {
    use core::fmt::{self, Display, Formatter};

    use cgp::core::base::traits::StaticFormat;
    use cgp::prelude::*;

    pub struct FieldName<Tag>(pub PhantomData<Tag>);

    impl<Tag> Display for FieldName<Tag>
    where
        Tag: StaticFormat,
    {
        fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
            Tag::fmt(formatter)
        }
    }

    #[test]
    fn the_name_is_printed() {
        assert_eq!(
            FieldName(PhantomData::<Symbol!("width")>).to_string(),
            "width"
        );
    }
}
