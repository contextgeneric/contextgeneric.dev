//! Code from `docs/reference/extensible-data/shapes/from_fields.md` — *`FromFields`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::{FromFields, ToFields};
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct ConfigFile {
        pub host: String,
        pub port: u16,
    }

    #[derive(HasFields)]
    pub struct Endpoint {
        pub host: String,
        pub port: u16,
    }

    pub fn convert<Source, Target>(source: Source) -> Target
    where
        Source: ToFields,
        Target: FromFields<Fields = Source::Fields>,
    {
        Target::from_fields(source.to_fields())
    }

    pub fn endpoint(file: ConfigFile) -> Endpoint {
        convert(file)
    }

    #[test]
    fn the_fields_arrive() {
        let endpoint = endpoint(ConfigFile {
            host: "localhost".to_owned(),
            port: 80,
        });

        assert_eq!(endpoint.host, "localhost");
        assert_eq!(endpoint.port, 80);
    }
}
