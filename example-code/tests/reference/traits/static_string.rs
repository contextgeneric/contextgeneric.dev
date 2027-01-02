//! Code from `docs/reference/type-level/static_string.md` — *`StaticString`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::StaticString;
    use cgp::prelude::*;

    pub fn missing_field<Tag>(_tag: PhantomData<Tag>) -> String
    where
        Tag: StaticString,
    {
        format!("missing field `{}`", Tag::VALUE)
    }

    #[test]
    fn the_message_has_the_name() {
        assert_eq!(
            missing_field(PhantomData::<Symbol!("height")>),
            "missing field `height`"
        );
    }
}

/// ## Forms: the text of a name or a position, and of an empty list.
pub mod forms {
    use cgp::core::field::traits::StaticString;
    use cgp::core::field::types::{Index, Nil};
    use cgp::prelude::*;
    use core::fmt::Display;

    pub fn tag_text<Tag>() -> String
    where
        Tag: Default + Display,
    {
        Tag::default().to_string()
    }

    #[test]
    fn both_kinds_of_tag_have_a_text() {
        assert_eq!(tag_text::<Symbol!("height")>(), "height");
        assert_eq!(tag_text::<Index<1>>(), "1");
        assert_eq!(Nil::VALUE, "");
    }
}
