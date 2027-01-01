//! Code from `docs/reference/namespaces/default_impl.md` — *`#[default_impl]`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/attributes/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    cgp_namespace! {
        new AppNamespace: DefaultNamespace
    }

    #[cgp_impl(new GreetHello)]
    #[default_impl(@app.GreeterComponent in AppNamespace)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace AppNamespace;
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }

    #[test]
    fn the_app_greets() {
        assert_eq!(App.greet(), "Hello!");
    }
}

/// ### A type, with the loop of the application.
pub mod a_type {
    use core::fmt::Display;

    use cgp::core::component::DefaultImpls1;
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    #[prefix(@app in DefaultNamespace)]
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

    #[cgp_impl(new ShowWithDisplay)]
    impl<Value> Shower<Value>
    where
        Value: Display,
    {
        fn show(&self, value: &Value) -> String {
            value.to_string()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            for <Value, Provider> in DefaultImpls1<ShowerComponent> {
                @app.ShowerComponent.Value: Provider,
            }

            @app.ShowerComponent.u64: ShowWithDisplay,
        }
    }

    check_components! {
        App {
            ShowerComponent: [String, u64],
        }
    }

    #[test]
    fn each_type_is_shown() {
        assert_eq!(App.show(&"a".to_owned()), "a");
        assert_eq!(App.show(&7u64), "7");
    }
}

/// ### A component without a prefix.
pub mod a_component_without_a_prefix {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    #[default_impl(GreeterComponent in DefaultNamespace)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }
}

/// ### Generic providers, and a provider with two entries.
pub mod generic_providers {
    use cgp::core::component::DefaultImpls1;
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanShow<Value> {
        fn show(&self, value: &Value) -> String;
    }

    cgp_namespace! {
        new AppNamespace: DefaultNamespace
    }

    #[cgp_impl(new ShowLength)]
    #[default_impl(Vec<T> in DefaultImpls1<ShowerComponent>)]
    #[default_impl(@app.ShowerComponent.Vec<T> in AppNamespace)]
    impl<T> Shower<Vec<T>> {
        fn show(&self, value: &Vec<T>) -> String {
            value.len().to_string()
        }
    }

    #[cgp_impl(new ShowStr)]
    #[default_impl(&'a str in DefaultImpls1<ShowerComponent>)]
    impl<'a> Shower<&'a str> {
        fn show(&self, value: &&'a str) -> String {
            (*value).to_owned()
        }
    }

    #[cgp_impl(new ShowArray)]
    #[default_impl([u8; N] in DefaultImpls1<ShowerComponent>)]
    impl<const N: usize> Shower<[u8; N]> {
        fn show(&self, _value: &[u8; N]) -> String {
            N.to_string()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            for <Value, Provider> in DefaultImpls1<ShowerComponent> {
                @app.ShowerComponent.Value: Provider,
            }
        }
    }

    check_components! {
        App {
            ShowerComponent: [Vec<u8>, &'static str, [u8; 4]],
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            namespace AppNamespace;
        }
    }

    check_components! {
        Other {
            ShowerComponent: Vec<u8>,
        }
    }
}

/// ### Generic providers: a parameter at the end of a path.
pub mod a_parameter_in_a_path {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanShow<Value: ?Sized> {
        fn show(&self, value: &Value) -> String;
    }

    cgp_namespace! {
        new AppNamespace: DefaultNamespace
    }

    #[cgp_impl(new ShowText)]
    #[default_impl(@app.ShowerComponent.T in AppNamespace)]
    impl<T> Shower<T>
    where
        T: core::fmt::Display,
    {
        fn show(&self, value: &T) -> String {
            value.to_string()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace AppNamespace;
        }
    }

    check_components! {
        App {
            ShowerComponent: [u8, String],
        }
    }
}
