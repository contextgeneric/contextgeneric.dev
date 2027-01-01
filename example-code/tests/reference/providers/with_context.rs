//! Code from `docs/reference/wiring/with_context.md` — *`WithContext`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::component::WithContext;
    use cgp::core::types::TypeProviderComponent;
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasNameType {
        type Name;
    }

    pub struct App;

    delegate_components! {
        App {
            type TypeProviderComponent = String;

            NameTypeProviderComponent: WithContext,
        }
    }

    check_components! {
        App {
            NameTypeProviderComponent,
        }
    }

    #[test]
    fn the_name_is_a_string() {
        let _: <App as HasNameType>::Name = String::new();
    }
}

/// ## Forms: a getter, with the impl of `HasField` by hand.
pub mod a_getter {
    use cgp::core::component::WithContext;
    use cgp::core::field::traits::HasField;
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    pub struct App {
        pub title: String,
    }

    impl HasField<NameGetterComponent> for App {
        type Value = String;

        fn get_field(&self, _tag: PhantomData<NameGetterComponent>) -> &String {
            &self.title
        }
    }

    delegate_components! {
        App {
            NameGetterComponent: WithContext,
        }
    }

    #[test]
    fn the_getter_reads_the_field_under_the_key() {
        assert_eq!(
            App {
                title: "Ada".to_owned()
            }
            .name(),
            "Ada"
        );
    }
}
