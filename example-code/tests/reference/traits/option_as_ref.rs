//! Code from `docs/reference/fields/option_as_ref.md` — *`OptionAsRef`*.

/// The example at the top of the page, and the bound of ## Forms.
pub mod example {
    use cgp::core::field::traits::{HasField, OptionAsRef};
    use cgp::prelude::*;

    #[cgp_fn]
    pub fn describe(&self, #[implicit] nickname: Option<&str>) -> String {
        match nickname {
            Some(name) => format!("also known as {name}"),
            None => "without a nickname".to_owned(),
        }
    }

    fn has_nickname<T>(value: &T) -> bool
    where
        T: HasField<Symbol!("nickname"), Value: OptionAsRef<str>>,
    {
        value.get_field(PhantomData).option_as_ref().is_some()
    }

    #[derive(HasField)]
    pub struct Person {
        pub nickname: Option<Box<str>>,
    }

    #[test]
    fn the_option_lends_a_str() {
        let person = Person { nickname: Some("Al".into()) };
        assert_eq!(person.describe(), "also known as Al");
        assert!(has_nickname(&person));
        assert_eq!(Person { nickname: None }.describe(), "without a nickname");
    }
}
