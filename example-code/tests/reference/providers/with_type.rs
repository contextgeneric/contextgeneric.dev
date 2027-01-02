//! Code from `docs/reference/wiring/with_type.md` — *`WithType`*.

/// The example at the top of the page, and the statement that does the same.
pub mod example {
    use cgp::core::types::WithType;
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    pub struct App;

    delegate_components! {
        App {
            ScalarTypeProviderComponent: WithType<f64>,
        }
    }

    check_components! {
        App {
            ScalarTypeProviderComponent,
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            type scalar_type_provider::Scalar = f64;
        }
    }

    #[test]
    fn both_set_the_type() {
        let _: <App as HasScalarType>::Scalar = 1.0f64;
        let _: <Other as HasScalarType>::Scalar = 1.0f64;
    }
}
