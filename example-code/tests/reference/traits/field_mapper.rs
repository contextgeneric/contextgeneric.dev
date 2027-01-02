//! Code from `docs/reference/fields/field_mapper.md` — *`FieldMapper`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::UseField;
    use cgp::core::field::traits::{FieldMapper, HasField};
    use cgp::prelude::*;

    #[cgp_component(PortReader)]
    pub trait CanReadPort {
        fn port(&self) -> &u16;
    }

    #[cgp_impl(new ReadConfigPort)]
    impl<Config> PortReader
    where
        Self: HasField<Symbol!("config"), Value = Config>,
        Config: HasField<Symbol!("port"), Value = u16>,
    {
        fn port(&self) -> &u16 {
            <UseField<Symbol!("config")>>::map_field(self, PhantomData::<()>, |config| {
                config.get_field(PhantomData)
            })
        }
    }

    #[derive(HasField)]
    pub struct Config {
        pub port: u16,
    }

    #[derive(HasField)]
    pub struct App {
        pub config: Config,
    }

    delegate_components! {
        App {
            PortReaderComponent: ReadConfigPort,
        }
    }

    check_components! {
        App {
            PortReaderComponent,
        }
    }

    #[test]
    fn the_nested_field_is_read() {
        assert_eq!(*App { config: Config { port: 80 } }.port(), 80);
    }
}
