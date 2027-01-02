//! Code from `docs/reference/fields/derive_has_field.md` — *`#[derive(HasField)]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/derives/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
        pub age: u8,
    }

    #[cgp_fn]
    pub fn greeting(&self, #[implicit] name: &str) -> String {
        format!("Hello, {name}!")
    }

    #[test]
    fn the_field_is_available() {
        assert_eq!(Person { name: "Ada".to_owned(), age: 36 }.greeting(), "Hello, Ada!");
    }
}

/// ## Forms: each row of the table, and a generic struct with a borrow.
pub mod forms {
    use cgp::core::field::traits::HasField;
    use cgp::core::field::types::Index;
    use cgp::prelude::*;

    #[derive(HasField)]
    pub struct Entry {
        pub r#type: String,
    }

    #[derive(HasField)]
    pub struct Point(pub f64, pub f64);

    #[derive(HasField)]
    pub struct App;

    #[derive(HasField)]
    pub struct Borrowed<'a, T>
    where
        T: Clone,
    {
        pub value: &'a T,
    }

    #[test]
    fn each_field_has_its_name() {
        let entry = Entry { r#type: "a".to_owned() };
        assert_eq!(entry.get_field(PhantomData::<Symbol!("type")>), "a");
        assert_eq!(*Point(1.0, 2.0).get_field(PhantomData::<Index<1>>), 2.0);
        assert_eq!(**Borrowed { value: &3 }.get_field(PhantomData::<Symbol!("value")>), 3);
    }
}

/// ## Errors: the `Deref` target that works around a `String`.
pub mod around_a_string {
    use core::ops::Deref;

    use cgp::prelude::*;

    #[derive(HasField)]
    pub struct Name {
        pub value: String,
    }

    impl Deref for Name {
        type Target = str;

        fn deref(&self) -> &str {
            &self.value
        }
    }
}
