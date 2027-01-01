//! Code from `docs/reference/abstract-types/is_type_component.md` — *`IsTypeComponent`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// ### A key of your own, with its check.
pub mod a_key_of_your_own {
    use cgp::core::component::IsTypeComponent;
    use cgp::prelude::*;

    #[cgp_component(TextTypeProvider)]
    pub trait HasTextType {
        type Text;

        const NAME: &str = "text";
    }

    #[cgp_provider]
    impl<Context, Type> TextTypeProvider<Context> for UseType<Type> {
        type Text = Type;
    }

    impl IsTypeComponent for TextTypeProviderComponent {}

    pub struct Document;

    delegate_components! {
        Document {
            type TextTypeProviderComponent = String;
        }
    }

    check_components! {
        Document {
            TextTypeProviderComponent,
        }
    }

    #[test]
    fn the_statement_sets_the_type() {
        let _: <Document as HasTextType>::Text = String::new();
    }
}
