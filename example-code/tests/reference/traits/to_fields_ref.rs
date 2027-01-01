//! Code from `docs/reference/extensible-data/shapes/to_fields_ref.md` — *`ToFieldsRef`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::ToFieldsRef;
    use cgp::core::field::types::{Cons, Nil};
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Config {
        pub host: String,
        pub port: u16,
    }

    pub fn address(config: &Config) -> String {
        let Cons(host, Cons(port, Nil)) = config.to_fields_ref();

        format!("{}:{}", host.value, port.value)
    }

    #[test]
    fn the_config_is_read() {
        let config = Config {
            host: "localhost".to_owned(),
            port: 80,
        };

        assert_eq!(address(&config), "localhost:80");
        assert_eq!(config.port, 80);
    }
}
