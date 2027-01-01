//! Code from `docs/reference/fields/use_fields.md` — *`UseFields`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::component::UseFields;
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasAddress {
        fn host(&self) -> &str;
        fn port(&self) -> u16;
    }

    #[derive(HasField)]
    pub struct App {
        pub host: String,
        pub port: u16,
    }

    delegate_components! {
        App {
            AddressGetterComponent: UseFields,
        }
    }

    check_components! {
        App {
            AddressGetterComponent,
        }
    }

    #[test]
    fn each_method_reads_its_field() {
        let app = App { host: "localhost".to_owned(), port: 80 };
        assert_eq!((app.host(), app.port()), ("localhost", 80));
    }
}
