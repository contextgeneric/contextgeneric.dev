//! Code from `docs/reference/fields/use_field_ref.md` — *`UseFieldRef`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::UseFieldRef;
    use cgp::prelude::*;

    pub struct Config {
        pub port: u16,
    }

    pub struct StoredConfig(pub Config);

    impl AsRef<Config> for StoredConfig {
        fn as_ref(&self) -> &Config {
            &self.0
        }
    }

    #[cgp_fn]
    pub fn port(
        &self,
        #[implicit(UseFieldRef<Symbol!("config"), Config>)] config: &Config,
    ) -> u16 {
        config.port
    }

    #[derive(HasField)]
    pub struct App {
        pub config: StoredConfig,
    }

    #[test]
    fn the_wrapper_lends_its_value() {
        assert_eq!(App { config: StoredConfig(Config { port: 80 }) }.port(), 80);
    }
}
