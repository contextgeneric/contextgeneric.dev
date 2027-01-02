//! Code from `docs/reference/wiring/with_provider.md` — *`WithProvider`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::component::WithProvider;
    use cgp::core::field::traits::FieldGetter;
    use cgp::prelude::*;

    pub struct ReadVersion;

    impl<Context, Tag> FieldGetter<Context, Tag> for ReadVersion {
        type Value = &'static str;

        fn get_field(_context: &Context, _tag: PhantomData<Tag>) -> &&'static str {
            &env!("CARGO_PKG_VERSION")
        }
    }

    #[cgp_getter]
    pub trait HasVersion {
        fn version(&self) -> &&'static str;
    }

    pub struct App;

    delegate_components! {
        App {
            VersionGetterComponent: WithProvider<ReadVersion>,
        }
    }

    check_components! {
        App {
            VersionGetterComponent,
        }
    }

    #[test]
    fn the_getter_reads_the_version() {
        assert_eq!(*App.version(), env!("CARGO_PKG_VERSION"));
    }
}

/// ## Expansion: the traits whose impls the page shows, for `cargo cgp expand`.
pub mod expansion {
    use cgp::prelude::*;

    #[cgp_type]
    pub trait HasScalarType {
        type Scalar;
    }

    #[cgp_getter]
    pub trait HasName {
        fn name(&self) -> &str;
    }
}
