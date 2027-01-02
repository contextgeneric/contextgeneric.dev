//! Code from `docs/reference/traits/display_impl_kind.md` — `DisplayImplKind`.

pub mod example {
    use core::fmt::Display;

    use cgp::core::base::traits::DisplayImplKind;
    use cgp::core::base::types::{IsImplemented, IsUnimplemented};
    use cgp::core::error::{ErrorWrapper, ErrorWrapperComponent};
    use cgp::prelude::*;

    pub trait IntoDetail<Kind> {
        fn into_detail(self) -> String;
    }

    impl<Detail: Display> IntoDetail<IsImplemented> for Detail {
        fn into_detail(self) -> String {
            self.to_string()
        }
    }

    impl IntoDetail<IsUnimplemented> for FormattedArguments<'_> {
        fn into_detail(self) -> String {
            self.arguments.to_string()
        }
    }

    #[cgp_impl(new WrapInBrackets)]
    #[use_type(HasErrorType.{Error = anyhow::Error})]
    impl<Detail> ErrorWrapper<Detail>
    where
        Detail: DisplayImplKind + IntoDetail<Detail::Kind>,
    {
        fn wrap_error(error: Error, detail: Detail) -> Error {
            error.context(format!("[{}]", detail.into_detail()))
        }
    }

    use cgp::core::error::ErrorTypeProviderComponent;
    use cgp_error_anyhow::UseAnyhowErrorType;

    pub struct App;

    delegate_components! {
        App {
            ErrorTypeProviderComponent: UseAnyhowErrorType,
            ErrorWrapperComponent: WrapInBrackets,
        }
    }

    #[test]
    fn one_entry_serves_both_kinds() {
        let error = <App as CanWrapError<&str>>::wrap_error(anyhow::anyhow!("offline"), "sync");
        assert_eq!(format!("{error:#}"), "[sync]: offline");
        let error = <App as CanWrapError<_>>::wrap_error(
            anyhow::anyhow!("offline"),
            FormattedArguments::new(format_args!("sync {}", 2)),
        );
        assert_eq!(format!("{error:#}"), "[sync 2]: offline");
    }
}
