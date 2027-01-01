//! Code from `docs/reference/fields/cgp_getter.md` — *`#[cgp_getter]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page, and a type with an impl by hand.
pub mod example {
    use cgp::core::field::impls::UseField;
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[derive(HasField)]
    pub struct Person {
        pub first_name: String,
    }

    delegate_components! {
        Person {
            NameGetterComponent: UseField<Symbol!("first_name")>,
        }
    }

    check_components! {
        Person {
            NameGetterComponent,
        }
    }

    pub struct Anonymous;

    impl HasName for Anonymous {
        fn name(&self) -> &str {
            "anonymous"
        }
    }

    #[test]
    fn the_table_names_the_field() {
        assert_eq!(Person { first_name: "Ada".to_owned() }.name(), "Ada");
        assert_eq!(Anonymous.name(), "anonymous");
    }
}

/// ## Forms: the provider trait with a name of its own, and a provider that computes the value.
pub mod forms {
    use cgp::prelude::*;

    #[cgp_getter(GetLength)]
    pub trait HasLength {
        fn length(&self) -> usize;
    }

    #[cgp_impl(new CountName)]
    impl GetLength {
        fn length(&self, #[implicit] name: &str) -> usize {
            name.len()
        }
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    delegate_components! {
        Person {
            GetLengthComponent: CountName,
        }
    }

    check_components! {
        Person {
            GetLengthComponent,
        }
    }

    #[test]
    fn the_provider_computes() {
        assert_eq!(Person { name: "Ada".to_owned() }.length(), 3);
    }
}
