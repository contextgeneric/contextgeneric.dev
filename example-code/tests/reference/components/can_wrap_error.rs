//! Code from `docs/reference/components/can_wrap_error.md` — `CanWrapError`.

pub mod example {
    use cgp::prelude::*;

    use crate::reference::components::can_raise_error::example::ParsePort;

    #[cgp_fn]
    #[uses(ParsePort, CanWrapError<String>)]
    #[use_type(HasErrorType.Error)]
    pub fn parse_admin_port(&self, raw: &str) -> Result<u16, Error> {
        self.parse_port(raw)
            .map_err(|error| Self::wrap_error(error, format!("admin port {raw:?}")))
    }

    use cgp_error_anyhow::UseAnyhowError;

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error: UseAnyhowError,
        }
    }

    #[test]
    fn the_detail_stands_before_the_error() {
        assert_eq!(
            format!("{:#}", App.parse_admin_port("x").unwrap_err()),
            "admin port \"x\": invalid digit found in string"
        );
    }
}

pub mod a_wrapper_of_your_own {
    use std::path::PathBuf;

    use cgp::core::error::{
        ErrorTypeProviderComponent, ErrorWrapper, ErrorWrapperComponent,
        ErrorWrapperWithContextComponent, WrapErrorWithoutContext,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::{RaiseAnyhowError, UseAnyhowErrorType};

    #[cgp_impl(new WrapPath)]
    #[use_type(HasErrorType.{Error = anyhow::Error})]
    impl ErrorWrapper<PathBuf> {
        fn wrap_error(error: Error, path: PathBuf) -> Error {
            error.context(format!("in {}", path.display()))
        }
    }

    pub struct App;

    delegate_components! {
        App {
            namespace DefaultNamespace;

            @cgp.core.error.ErrorTypeProviderComponent: UseAnyhowErrorType,
            @cgp.core.error.raiser: RaiseAnyhowError,
            @cgp.core.error.wrapper.ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
            @cgp.core.error.wrapper.ErrorWrapperComponent.PathBuf: WrapPath,
            @cgp.core.error.wrapper.ErrorWrapperComponent.<'a> FormattedArguments<'a>: RaiseAnyhowError,
        }
    }

    check_components! {
        App {
            ErrorWrapperComponent: [PathBuf, FormattedArguments<'static>],
            ErrorWrapperWithContextComponent: [PathBuf, FormattedArguments<'static>],
        }
    }

    #[test]
    fn the_path_is_added() {
        let error = <App as CanWrapError<PathBuf>>::wrap_error(
            anyhow::anyhow!("no such file"),
            PathBuf::from("app.toml"),
        );
        assert_eq!(format!("{error:#}"), "in app.toml: no such file");
    }
}
