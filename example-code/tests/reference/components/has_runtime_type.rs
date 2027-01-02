//! Code from `docs/reference/handlers/components/has_runtime_type.md` — *`HasRuntimeType`*.

/// The example at the top of the page.
pub mod example {
    use cgp::extra::runtime::runtime_type_provider;
    use cgp::prelude::*;

    pub struct SystemRuntime;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;
            type @cgp.extra.runtime.runtime_type_provider::Runtime = SystemRuntime;
        }
    }
}

/// ## Forms: each way to name the type.
pub mod forms {
    use cgp::extra::runtime::{HasRuntimeType, RuntimeOf, runtime_type_provider};
    use cgp::prelude::*;

    use super::example::{App, SystemRuntime};

    pub struct Plain;

    delegate_components! {
        Plain {
            type runtime_type_provider::Runtime = SystemRuntime;
        }
    }

    #[cgp_fn]
    #[use_type(HasRuntimeType.Runtime)]
    pub fn same(runtime: Runtime) -> Runtime {
        runtime
    }

    pub fn of_app(runtime: RuntimeOf<App>) -> SystemRuntime {
        Plain::same(App::same(runtime))
    }
}
