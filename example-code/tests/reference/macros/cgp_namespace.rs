//! Code from `docs/reference/namespaces/cgp_namespace.md` — *`cgp_namespace!`*.
//!
//! The snippets that the page rejects are in `tests/compile_fail/reference/macros/`.

/// The example at the top of the page.
pub mod example {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    cgp_namespace! {
        new AppNamespace: DefaultNamespace {
            @app.GreeterComponent: GreetHello,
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

/// ### The header: entries without `new`, a parameter, a parent of another module, and no braces.
pub mod the_header {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    pub trait CanShow<Value: ?Sized> {
        fn show(&self, value: &Value) -> String;
    }

    #[cgp_impl(new ShowWithDisplay)]
    impl<Value: ?Sized> Shower<Value>
    where
        Value: core::fmt::Display,
    {
        fn show(&self, value: &Value) -> String {
            value.to_string()
        }
    }

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub mod names {
        use cgp::prelude::*;

        cgp_namespace! { new BaseNamespace }
    }

    use names::BaseNamespace;

    cgp_namespace! {
        BaseNamespace {
            GreeterComponent: GreetHello,
        }
    }

    cgp_namespace! {
        new ChildNamespace: names::BaseNamespace
    }

    cgp_namespace! {
        <T> new ListNamespace<T> {
            Vec<T>: ShowWithDisplay,
        }
    }

    cgp_namespace! {
        <'a> new ReferenceNamespace<'a> {
            &'a u8: ShowWithDisplay,
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace ChildNamespace;
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }
}

/// ### Entries: a route, and the other forms.
pub mod entries {
    use cgp::core::error::ErrorRaiserComponent;
    use cgp::core::error::error_type_provider::Error;
    use cgp::extra::error::ReturnError;
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    pub trait CanShow<Value: ?Sized> {
        fn show(&self, value: &Value) -> String;
    }

    #[cgp_impl(new ShowWithDisplay)]
    impl<Value: ?Sized> Shower<Value>
    where
        Value: core::fmt::Display,
    {
        fn show(&self, value: &Value) -> String {
            value.to_string()
        }
    }

    #[cgp_component(Greeter)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    #[cgp_type]
    #[prefix(@app.types in DefaultNamespace)]
    pub trait HasWidthType {
        type Width;
    }

    delegate_components! {
        new AppComponents {
            GreeterComponent: GreetHello,
        }
    }

    cgp_namespace! {
        new DefaultShowers {
            String: ShowWithDisplay,
        }
    }

    cgp_namespace! {
        new AppNamespace: DefaultNamespace {
            type @app.types.width_type_provider::Width = u32;
            open ShowerComponent;

            for <T, Provider> in DefaultShowers {
                @ShowerComponent.T: Provider,
            }

            @cgp.core.error => @app.error,
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace AppNamespace;
            type @app.error.Error = String;

            @app.error.raiser: ReturnError,
            @app.GreeterComponent: GreetHello,
        }
    }

    check_components! {
        App {
            WidthTypeProviderComponent,
            ShowerComponent: String,
            cgp::core::error::ErrorTypeProviderComponent,
            ErrorRaiserComponent: String,
            GreeterComponent,
        }
    }
}

/// ### Entries: `->` takes the provider from another table, and `namespace` stands alone.
pub mod entries_of_other_tables {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    delegate_components! {
        new AppComponents {
            GreeterComponent: GreetHello,
        }
    }

    cgp_namespace! {
        new ArrowNamespace {
            GreeterComponent -> AppComponents,
        }
    }

    cgp_namespace! {
        new OuterNamespace {
            namespace ArrowNamespace;
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace OuterNamespace;
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }
}

/// ### Joining: a direct impl beside the namespace.
pub mod joining {
    use cgp::prelude::*;

    #[cgp_component(Greeter)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
        }
    }

    impl CanGreet for App {
        fn greet(&self) -> String {
            "Hi!".to_owned()
        }
    }

    #[test]
    fn the_direct_impl_serves() {
        assert_eq!(App.greet(), "Hi!");
    }
}

/// ### Copying entries with a loop.
pub mod copying_entries_with_a_loop {
    use core::fmt::{Debug, Display};

    use cgp::prelude::*;

    #[cgp_component(Shower)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanShow<Value> {
        fn show(&self, value: &Value) -> String;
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

    #[cgp_impl(new ShowWithDebug)]
    impl<Value> Shower<Value>
    where
        Value: Debug,
    {
        fn show(&self, value: &Value) -> String {
            format!("{value:?}")
        }
    }

    cgp_namespace! {
        new DefaultShowers {
            [String, u64]: ShowWithDisplay,
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            for <Value, Provider> in DefaultShowers {
                @app.ShowerComponent.Value: Provider,
            }

            @app.ShowerComponent.bool: ShowWithDebug,
        }
    }

    check_components! {
        App {
            ShowerComponent: [String, u64, bool],
        }
    }

    #[test]
    fn each_type_is_shown() {
        assert_eq!(App.show(&7u64), "7");
        assert_eq!(App.show(&"a".to_owned()), "a");
        assert_eq!(App.show(&true), "true");
    }
}

/// ### Copying entries with a loop: a provider around each one, and a `where` clause that leaves a
/// type of this crate out.
pub mod wrappers_and_where {
    use core::fmt::{Debug, Display};

    use cgp::prelude::*;

    #[cgp_component(Shower)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanShow<Value> {
        fn show(&self, value: &Value) -> String;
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

    #[cgp_impl(new ShowWithDebug)]
    impl<Value> Shower<Value>
    where
        Value: Debug,
    {
        fn show(&self, value: &Value) -> String {
            format!("{value:?}")
        }
    }

    cgp_namespace! {
        new DefaultShowers {
            [Secret, u64]: ShowWithDisplay,
        }
    }

    #[derive(Debug)]
    pub struct Secret;

    impl Display for Secret {
        fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
            formatter.write_str("secret")
        }
    }

    #[cgp_impl(new ShowInBrackets<Inner>)]
    #[use_provider(Inner: Shower<Value>)]
    impl<Value, Inner> Shower<Value> {
        fn show(&self, value: &Value) -> String {
            format!("[{}]", Inner::show(self, value))
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            for <Value, Provider> in DefaultShowers where Value: Copy {
                @app.ShowerComponent.Value: ShowInBrackets<Provider>,
            }

            @app.ShowerComponent.Secret: ShowWithDebug,
        }
    }

    check_components! {
        App {
            ShowerComponent: [Secret, u64],
        }
    }

    #[test]
    fn the_loop_serves_the_copy_type() {
        assert_eq!(App.show(&7u64), "[7]");
        assert_eq!(App.show(&Secret), "Secret");
    }
}

/// ## Errors: an unsized key at a path is inherited.
pub mod an_unsized_key_at_a_path {
    use cgp::prelude::*;

    #[cgp_component(Shower)]
    #[prefix(@app in DefaultNamespace)]
    pub trait CanShow<Value: ?Sized> {
        fn show(&self, value: &Value) -> String;
    }

    #[cgp_impl(new ShowWithDisplay)]
    impl<Value: ?Sized> Shower<Value>
    where
        Value: core::fmt::Display,
    {
        fn show(&self, value: &Value) -> String {
            value.to_string()
        }
    }

    cgp_namespace! {
        new BaseNamespace: DefaultNamespace {
            @app.ShowerComponent.str: ShowWithDisplay,
        }
    }

    cgp_namespace! {
        new ChildNamespace: BaseNamespace
    }

    pub struct App;

    delegate_components! {
        App {
            namespace ChildNamespace;
        }
    }

    check_components! {
        App {
            ShowerComponent: str,
        }
    }
}
