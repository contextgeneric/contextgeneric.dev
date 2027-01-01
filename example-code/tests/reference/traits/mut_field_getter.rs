//! Code from `docs/reference/fields/mut_field_getter.md` — *`MutFieldGetter`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::field::impls::UseField;
    use cgp::prelude::*;

    #[cgp_getter]
    pub trait HasCounter {
        fn counter(&mut self) -> &mut u64;
    }

    #[derive(HasField)]
    pub struct App {
        pub request_count: u64,
    }

    delegate_components! {
        App {
            CounterGetterComponent: UseField<Symbol!("request_count")>,
        }
    }

    check_components! {
        App {
            CounterGetterComponent,
        }
    }

    #[test]
    fn the_getter_writes() {
        let mut app = App { request_count: 0 };
        *app.counter() += 1;
        assert_eq!(app.request_count, 1);
    }
}
