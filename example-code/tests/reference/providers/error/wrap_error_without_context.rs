//! Code from `docs/reference/providers/error/wrap_error_without_context.md`.

pub mod example {
    use std::path::PathBuf;

    use cgp::core::error::{
        ErrorTypeProviderComponent, ErrorWrapper, ErrorWrapperComponent,
        ErrorWrapperWithContextComponent, WrapErrorWithoutContext,
    };
    use cgp::prelude::*;
    use cgp_error_anyhow::UseAnyhowErrorType;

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
            ErrorTypeProviderComponent: UseAnyhowErrorType,
            ErrorWrapperComponent: WrapPath,
            ErrorWrapperWithContextComponent: WrapErrorWithoutContext,
        }
    }

    check_components! {
        App {
            ErrorWrapperWithContextComponent: PathBuf,
        }
    }

    #[test]
    fn the_plain_wrapper_adds_the_detail() {
        let error = App.wrap_error_with_context(anyhow::anyhow!("no such file"), "app.toml".into());
        assert_eq!(format!("{error:#}"), "in app.toml: no such file");
    }
}
