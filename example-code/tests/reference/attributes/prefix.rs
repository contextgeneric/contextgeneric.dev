//! Code from `docs/reference/namespaces/prefix.md` — *`#[prefix]`*.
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

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @app.GreeterComponent: GreetHello,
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

/// ## Forms: a type as a segment, a namespace with an argument, type parameters, and two
/// namespaces.
pub mod forms {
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

    pub struct Shop;

    cgp_namespace! {
        <T> new ListNamespace<T>
    }

    cgp_namespace! {
        new ByteNamespace: ListNamespace<u8>
    }

    #[cgp_component(Greeter)]
    #[prefix(@Shop in DefaultNamespace)]
    #[prefix(@app.auth in ListNamespace<u8>)]
    pub trait CanGreet {
        fn greet(&self) -> String;
    }

    #[cgp_impl(new GreetHello)]
    impl Greeter {
        fn greet(&self) -> String {
            "Hello!".to_owned()
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @Shop.GreeterComponent: GreetHello,
            @app.ShowerComponent.String: ShowWithDisplay,
        }
    }

    check_components! {
        App {
            GreeterComponent,
            ShowerComponent: String,
        }
    }

    pub struct Other;

    delegate_components! {
        Other {
            namespace ByteNamespace;

            @app.auth.GreeterComponent: GreetHello,
        }
    }

    check_components! {
        Other {
            GreeterComponent,
        }
    }
}

/// ## Forms: without the namespace, a table names the key alone.
pub mod without_the_namespace {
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

    pub struct App;

    delegate_components! {
        App {
            GreeterComponent: GreetHello,
        }
    }

    check_components! {
        App {
            GreeterComponent,
        }
    }
}

/// ## Paths of CGP's own components. Each entry is for one path of the table.
pub mod paths_of_cgps_own_components {
    use cgp::core::error::error_type_provider::Error;
    use cgp::core::error::{ErrorRaiserComponent, ErrorWrapperComponent};
    use cgp::core::log::{
        CommonLogFieldsGetterComponent, EnableLog, IgnoreLog, LevelInfo, LogFilterComponent,
        LoggerComponent, NoCommonLogFields,
    };
    use cgp::extra::error::{DiscardDetail, ReturnError};
    use cgp::extra::handler::{ComputerComponent, ReturnInput};
    use cgp::prelude::*;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
            type @cgp.core.error.Error = String;

            @cgp.core.error.raiser.ErrorRaiserComponent: ReturnError,
            @cgp.core.error.wrapper.ErrorWrapperComponent: DiscardDetail,
            @cgp.core.log.logger: IgnoreLog,
            @cgp.core.log.filter: EnableLog,
            @cgp.core.log.fields: NoCommonLogFields,
            @cgp.extra.handler.ComputerComponent: ReturnInput,
        }
    }

    check_components! {
        App {
            cgp::core::error::ErrorTypeProviderComponent,
            ErrorRaiserComponent: String,
            ErrorWrapperComponent: u8,
            LoggerComponent: (LevelInfo, u8),
            LogFilterComponent: LevelInfo,
            CommonLogFieldsGetterComponent,
            ComputerComponent: ((), u8),
        }
    }
}

/// ## Errors: the attribute on `#[cgp_auto_getter]` does nothing.
pub mod on_an_auto_getter {
    use cgp::prelude::*;

    #[cgp_auto_getter]
    #[prefix(@app in DefaultNamespace)]
    pub trait HasName {
        fn name(&self) -> &str;
    }

    #[derive(HasField)]
    pub struct Person {
        pub name: String,
    }

    #[test]
    fn the_getter_still_works() {
        assert_eq!(
            Person {
                name: "Ada".to_owned()
            }
            .name(),
            "Ada"
        );
    }
}
