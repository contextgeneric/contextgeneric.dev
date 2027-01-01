//! Code from `docs/reference/abstract-types/use_type_provider.md` — *`UseType`*.

/// The two tables at the top of the page, which mean the same.
pub mod example {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar: Copy;
    }

    pub struct App;

    pub struct TestApp;

    delegate_components! {
        App {
            type scalar_type_provider::Scalar = f64;
        }
    }

    delegate_components! {
        TestApp {
            ScalarTypeProviderComponent: UseType<f64>,
        }
    }

    check_components! {
        App {
            ScalarTypeProviderComponent,
        }
    }

    check_components! {
        TestApp {
            ScalarTypeProviderComponent,
        }
    }

    #[test]
    fn both_tables_choose_f64() {
        let _: <App as HasScalarType>::Scalar = 1.0f64;
        let _: <TestApp as HasScalarType>::Scalar = 1.0f64;
    }
}
