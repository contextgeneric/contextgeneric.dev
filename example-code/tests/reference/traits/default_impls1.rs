//! Code from `docs/reference/namespaces/default_impls1.md` — *`DefaultImpls1`*.

/// The example at the top of the page.
pub mod example {
    use cgp::core::component::DefaultImpls1;
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    pub trait CanShow<Value> {
        fn show(&self, value: &Value) -> String;
    }

    #[cgp_impl(new ShowString)]
    #[default_impl(String in DefaultImpls1<ShowerComponent>)]
    impl Shower<String> {
        fn show(&self, value: &String) -> String {
            value.clone()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open ShowerComponent;

            for <Value, Provider> in DefaultImpls1<ShowerComponent> {
                @ShowerComponent.Value: Provider,
            }
        }
    }

    check_components! {
        App {
            ShowerComponent: String,
        }
    }

    #[test]
    fn the_default_serves() {
        assert_eq!(App.show(&"a".to_owned()), "a");
    }
}

/// ## Forms: a second set of defaults.
pub mod a_second_set_of_defaults {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    pub trait CanShow<Value> {
        fn show(&self, value: &Value) -> String;
    }

    cgp_namespace! { new DefaultShowers }

    #[cgp_impl(new ShowQuoted)]
    #[default_impl(String in DefaultShowers)]
    impl Shower<String> {
        fn show(&self, value: &String) -> String {
            format!("{value:?}")
        }
    }

    pub struct App;

    delegate_components! {
        App {
            open ShowerComponent;

            for <Value, Provider> in DefaultShowers {
                @ShowerComponent.Value: Provider,
            }
        }
    }

    check_components! {
        App {
            ShowerComponent: String,
        }
    }
}
