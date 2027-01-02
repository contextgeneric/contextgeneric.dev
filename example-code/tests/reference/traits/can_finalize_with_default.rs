//! Code from `docs/reference/extensible-data/optional-fields/can_finalize_with_default.md` — *`CanFinalizeWithDefault`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{BuildField, HasBuilder};
    use cgp::extra::field::impls::CanFinalizeWithDefault;
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Config {
        pub host: String,
        pub port: u16,
    }

    pub fn config(host: String) -> Config {
        Config::builder()
            .build_field(PhantomData::<Symbol!("host")>, host)
            .finalize_with_default()
    }

    #[test]
    fn the_port_is_zero() {
        assert_eq!(config("a".to_owned()).port, 0);
        assert_eq!(config("a".to_owned()).host, "a");
    }
}

/// ## Errors: a set field needs no `Default` in a builder from `builder()`.
pub mod errors {
    use cgp::core::field::traits::{BuildField, HasBuilder};
    use cgp::extra::field::impls::CanFinalizeWithDefault;
    use cgp::prelude::*;

    pub struct Port(pub u16);

    #[derive(CgpData)]
    pub struct Server {
        pub host: String,
        pub port: Port,
    }

    #[test]
    fn the_port_is_set() {
        let server = Server::builder()
            .build_field(PhantomData::<Symbol!("port")>, Port(80))
            .finalize_with_default();

        assert_eq!(server.port.0, 80);
        assert_eq!(server.host, "");
    }
}
