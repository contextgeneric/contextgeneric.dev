//! Code from `docs/reference/extensible-data/optional-fields/has_optional_builder.md` — *`HasOptionalBuilder`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::field::impls::{CanFinalizeWithDefault, HasOptionalBuilder, SetOptional};
    use cgp::prelude::*;

    #[derive(CgpData)]
    pub struct Config {
        pub host: String,
        pub port: u16,
    }

    pub fn config(host: String, port: Option<u16>) -> Config {
        let mut builder = Config::optional_builder().set(PhantomData::<Symbol!("host")>, host);

        if let Some(port) = port {
            builder = builder.set(PhantomData::<Symbol!("port")>, port);
        }

        builder.finalize_with_default()
    }

    #[test]
    fn the_port_is_optional() {
        assert_eq!(config("a".to_owned(), Some(80)).port, 80);
        assert_eq!(config("a".to_owned(), None).port, 0);
        assert_eq!(config("a".to_owned(), None).host, "a");
    }

    #[test]
    fn a_field_is_read_as_an_option() {
        let builder = Config::optional_builder().set(PhantomData::<Symbol!("port")>, 80);

        assert_eq!(builder.port, Some(80));
        assert_eq!(builder.host, None);
    }
}
