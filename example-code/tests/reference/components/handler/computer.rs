//! Code from `docs/reference/handlers/components/computer.md` — *`Computer`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/components/`.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::handler::{CanCompute, Computer, ComputerComponent};
    use cgp::prelude::*;

    #[cgp_impl(new ToFahrenheit)]
    impl<Code> Computer<Code, f64> {
        type Output = f64;

        fn compute(&self, _code: PhantomData<Code>, celsius: f64) -> f64 {
            celsius * 1.8 + 32.0
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: ToFahrenheit,
        }
    }

    pub fn convert(celsius: f64) -> f64 {
        App.compute(PhantomData::<()>, celsius)
    }

    #[test]
    fn the_value_is_converted() {
        assert_eq!(convert(100.0), 212.0);
    }
}

/// ## Forms: the bound, and a borrowed output.
pub mod forms {
    use cgp::extra::handler::{CanCompute, Computer, ComputerComponent};
    use cgp::prelude::*;

    use super::example;

    pub fn run<App: CanCompute<(), f64, Output = f64>>(app: &App) -> f64 {
        app.compute(PhantomData, 0.0)
    }

    #[cgp_impl(new FirstWord)]
    impl<'a, Code> Computer<Code, &'a str> {
        type Output = &'a str;

        fn compute(&self, _code: PhantomData<Code>, text: &'a str) -> &'a str {
            text.split(' ').next().unwrap_or(text)
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: FirstWord,
        }
    }

    #[test]
    fn the_word_is_borrowed() {
        assert_eq!(run(&example::App), 32.0);
        assert_eq!(App.compute(PhantomData::<()>, "a b"), "a");
    }
}

/// ### A handler in a field. The page leaves out the inner context.
pub mod a_handler_in_a_field {
    use cgp::core::field::impls::UseField;

    #[derive(HasField)]
    pub struct Outer {
        pub inner: Inner,
    }

    delegate_components! {
        Outer {
            namespace DefaultNamespace;

            @cgp.extra.handler.ComputerComponent: UseField<Symbol!("inner")>,
        }
    }

    use cgp::extra::handler::{CanCompute, ComputerComponent};
    use cgp::prelude::*;

    use super::example::App as Inner;

    #[test]
    fn the_inner_context_answers() {
        assert_eq!(Outer { inner: Inner }.compute(PhantomData::<()>, 0.0), 32.0);
    }
}
