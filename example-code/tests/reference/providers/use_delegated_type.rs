//! Code from `docs/reference/abstract-types/use_delegated_type.md` — *`UseDelegatedType`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page. `with_delegated_type.rs` has the form for a `#[cgp_type]`
/// trait.
pub mod example {
    use cgp::core::types::HasType;
    use cgp::core::types::{TypeProviderComponent, UseDelegatedType};
    use cgp::prelude::*;

    pub struct ScalarTag;
    pub struct NameTag;

    pub struct AppTypes;

    delegate_components! {
        AppTypes {
            ScalarTag: f64,
            NameTag: String,
        }
    }

    pub struct App;

    delegate_components! {
        App {
            TypeProviderComponent: UseDelegatedType<AppTypes>,
        }
    }

    check_components! {
        App {
            TypeProviderComponent: [ScalarTag, NameTag],
        }
    }

    #[test]
    fn each_tag_has_its_type() {
        let _: <App as HasType<ScalarTag>>::Type = 1.0f64;
        let _: <App as HasType<NameTag>>::Type = String::new();
    }
}
