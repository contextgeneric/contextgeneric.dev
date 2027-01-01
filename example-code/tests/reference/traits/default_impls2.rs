//! Code from `docs/reference/namespaces/default_impls2.md` — *`DefaultImpls2`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/traits/`.

/// The example at the top of the page.
pub mod example {
    use cgp::core::component::DefaultImpls2;
    use cgp::prelude::*;

    #[cgp_component(Converter)]
    pub trait CanConvert<Source, Target> {
        fn convert(&self, value: &Source) -> Target;
    }

    #[cgp_impl(new ConvertLength)]
    #[default_impl(String in DefaultImpls2<ConverterComponent, usize>)]
    impl Converter<String, usize> {
        fn convert(&self, value: &String) -> usize {
            value.len()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open ConverterComponent;

            for <Source, Provider> in DefaultImpls2<ConverterComponent, usize> {
                @ConverterComponent.Source.usize: Provider,
            }
        }
    }

    check_components! {
        App {
            ConverterComponent: (String, usize),
        }
    }

    #[test]
    fn the_default_converts() {
        let length: usize = App.convert(&"four".to_owned());

        assert_eq!(length, 4);
    }
}
