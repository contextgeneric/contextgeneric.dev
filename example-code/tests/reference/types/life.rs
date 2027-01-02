//! Code from `docs/reference/type-level/life.md` — *`Life`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/types/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::HasField;
    use cgp::core::field::types::Life;
    use cgp::prelude::*;

    #[cgp_component(ReferenceGetter)]
    pub trait HasReference<'a, T: 'a + ?Sized> {
        fn get_reference(&self) -> &'a T;
    }

    pub struct Config {
        pub name: String,
    }

    #[cgp_impl(new GetConfig)]
    #[uses(HasField<Symbol!("config"), Value = &'a Config>)]
    impl<'a> ReferenceGetter<'a, Config> {
        fn get_reference(&self) -> &'a Config {
            self.get_field(PhantomData::<Symbol!("config")>)
        }
    }

    #[derive(HasField)]
    pub struct App<'a> {
        pub config: &'a Config,
    }

    delegate_components! {
        <'a> App<'a> {
            ReferenceGetterComponent: GetConfig,
        }
    }

    check_components! {
        <'a> App<'a> {
            ReferenceGetterComponent: (Life<'a>, Config),
        }
    }

    #[test]
    fn the_context_lends_its_config() {
        let config = Config {
            name: "demo".to_owned(),
        };
        let app = App { config: &config };
        let lent: &Config = app.get_reference();

        assert_eq!(lent.name, "demo");
    }
}
