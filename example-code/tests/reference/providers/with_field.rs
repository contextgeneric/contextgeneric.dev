//! Code from `docs/reference/wiring/with_field.md` — *`WithField`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::WithField;
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    #[derive(HasField)]
    pub struct Window {
        pub width: f32,
        pub height: f32,
    }

    delegate_components! {
        Window {
            ScalarTypeProviderComponent: WithField<Symbol!("width")>,
        }
    }

    check_components! {
        Window {
            ScalarTypeProviderComponent,
        }
    }

    #[test]
    fn the_type_is_that_of_the_field() {
        let _: <Window as HasScalarType>::Scalar = 1.0f32;
    }
}

/// ## Forms: a getter, with and without the alias.
pub mod a_getter {
    use cgp::core::field::impls::{UseField, WithField};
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
            NameGetterComponent: WithField<Symbol!("first_name")>,
        }
    }

    #[derive(HasField)]
    pub struct Pet {
        pub nickname: String,
    }

    delegate_components! {
        Pet {
            NameGetterComponent: UseField<Symbol!("nickname")>,
        }
    }

    #[test]
    fn both_read_the_field() {
        assert_eq!(
            Person {
                first_name: "Ada".to_owned()
            }
            .name(),
            "Ada"
        );
        assert_eq!(
            Pet {
                nickname: "Rex".to_owned()
            }
            .name(),
            "Rex"
        );
    }
}
