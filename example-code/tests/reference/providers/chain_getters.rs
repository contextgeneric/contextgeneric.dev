//! Code from `docs/reference/fields/chain_getters.md` — *`ChainGetters`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page, and the table of ## Forms.
pub mod example {
    use cgp::core::field::impls::{ChainGetters, CopyField, UseField};
    use cgp::prelude::*;

    type ConfigPort = ChainGetters<Product![
        UseField<Symbol!("config")>,
        UseField<Symbol!("port")>,
    ]>;

    #[cgp_fn]
    pub fn port(&self, #[implicit(CopyField<ConfigPort>)] port: u16) -> u16 {
        port
    }

    #[derive(HasField)]
    pub struct Config {
        pub port: u16,
    }

    #[derive(HasField)]
    pub struct App {
        pub config: Config,
    }

    use cgp::core::component::WithProvider;

    #[cgp_getter]
    pub trait HasPort {
        fn config_port(&self) -> &u16;
    }

    delegate_components! {
        App {
            PortGetterComponent: WithProvider<ConfigPort>,
        }
    }

    check_components! {
        App {
            PortGetterComponent,
        }
    }

    #[test]
    fn the_nested_field_is_read() {
        let app = App { config: Config { port: 80 } };
        assert_eq!((app.port(), *app.config_port()), (80, 80));
    }
}
