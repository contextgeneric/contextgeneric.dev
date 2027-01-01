//! Code from `docs/reference/wiring/with_delegated_type.md` — *`WithDelegatedType`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::types::WithDelegatedType;
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    #[cgp_type]
    pub trait HasIndexType {
        type Index;
    }

    delegate_components! {
        new AppTypes {
            ScalarTypeProviderComponent: f64,
            IndexTypeProviderComponent: usize,
        }
    }

    pub struct App;

    delegate_components! {
        App {
            [ScalarTypeProviderComponent, IndexTypeProviderComponent]: WithDelegatedType<AppTypes>,
        }
    }

    check_components! {
        App {
            ScalarTypeProviderComponent,
            IndexTypeProviderComponent,
        }
    }

    #[test]
    fn the_types_come_from_the_table() {
        let _: <App as HasScalarType>::Scalar = 1.0f64;
        let _: <App as HasIndexType>::Index = 1usize;
    }
}

/// ## Forms: a `type` statement in the table of types gives the provider, and not the type.
pub mod a_type_statement_in_the_table {
    use cgp::core::types::WithDelegatedType;
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    delegate_components! {
        new AppTypes {
            type scalar_type_provider::Scalar = f64;
        }
    }

    pub struct App;

    delegate_components! {
        App {
            ScalarTypeProviderComponent: WithDelegatedType<AppTypes>,
        }
    }

    #[test]
    fn the_scalar_is_the_provider() {
        let _: <App as HasScalarType>::Scalar = UseType::<f64>(PhantomData);
    }
}
