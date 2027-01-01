//! Code from `docs/reference/extensible-data/shapes/to_fields.md` — *`ToFields`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::traits::ToFields;
    use cgp::core::field::types::{Cons, Nil};
    use cgp::prelude::*;

    #[derive(HasFields)]
    pub struct Config {
        pub host: String,
        pub port: u16,
    }

    pub fn into_parts(config: Config) -> (String, u16) {
        let Cons(host, Cons(port, Nil)) = config.to_fields();

        (host.value, port.value)
    }

    #[test]
    fn the_fields_move_out() {
        assert_eq!(
            into_parts(Config {
                host: "localhost".to_owned(),
                port: 80
            }),
            ("localhost".to_owned(), 80)
        );
    }
}
