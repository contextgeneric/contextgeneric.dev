//! Code from `docs/reference/wiring/with_field_ref.md` — *`WithFieldRef`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/providers/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::WithFieldRef;
    use cgp::prelude::*;

    pub struct Config {
        pub port: u16,
    }

    #[cgp_getter]
    pub trait HasConfig {
        fn config(&self) -> &Config;
    }

    #[derive(HasField)]
    pub struct App {
        pub config: Box<Config>,
    }

    delegate_components! {
        App {
            ConfigGetterComponent: WithFieldRef<Symbol!("config"), Config>,
        }
    }

    check_components! {
        App {
            ConfigGetterComponent,
        }
    }

    #[test]
    fn the_getter_borrows_from_the_box() {
        let app = App {
            config: Box::new(Config { port: 8080 }),
        };
        assert_eq!(app.config().port, 8080);
    }
}

/// ## Forms: a getter with `&mut self`.
pub mod a_mutable_getter {
    use cgp::core::field::impls::WithFieldRef;
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasCount {
        fn count(&mut self) -> &mut u32;
    }

    #[derive(HasField)]
    pub struct App {
        pub count: Box<u32>,
    }

    delegate_components! {
        App {
            CountGetterComponent: WithFieldRef<Symbol!("count"), u32>,
        }
    }

    #[test]
    fn the_getter_changes_the_value() {
        let mut app = App { count: Box::new(1) };
        *app.count() += 1;
        assert_eq!(*app.count, 2);
    }
}
