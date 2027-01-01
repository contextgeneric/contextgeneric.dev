//! Code from `docs/reference/extensible-data/shapes/has_fields_ref.md` — *`HasFieldsRef`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::HasFieldsRef;
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Config {
        pub host: String,
        pub port: u16,
    }

    pub type ConfigRef<'a> = <Config as HasFieldsRef>::FieldsRef<'a>;

    pub fn listed<'a>(fields: ConfigRef<'a>) -> Struct! { host: &'a String, port: &'a u16 } {
        fields
    }
}

/// ## Forms: a reference to a reference, and a variant without fields.
pub mod forms {
    use cgp::core::field::traits::HasFieldsRef;
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Word<'a> {
        pub text: &'a str,
    }

    #[derive(HasFields)]
    pub enum Status {
        Active(u64),
        Closed,
    }

    pub fn word<'a, 'b>(
        fields: <Word<'b> as HasFieldsRef>::FieldsRef<'a>,
    ) -> Struct! { text: &'a &'b str } {
        fields
    }

    pub fn status<'a>(
        fields: <Status as HasFieldsRef>::FieldsRef<'a>,
    ) -> Enum! { Active(&'a u64), Closed } {
        fields
    }
}

/// ## Errors: the bound with one lifetime takes a type that borrows.
pub mod errors {
    use super::super::super::shapes::example::describe;
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Word<'a> {
        pub text: &'a str,
    }

    #[test]
    fn the_word_is_described() {
        let text = "hi".to_owned();

        assert_eq!(describe(&Word { text: &text }), "text=hi;");
    }
}
